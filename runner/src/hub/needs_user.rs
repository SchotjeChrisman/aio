//! Accounts that need the user (SPEC 8.6): a connector's `needs_user` event passes through
//! the runner on its way to the apps, and the runner tells every client once per new step,
//! with a `needs_user` message (the notification) and a badge on each app it went to. The
//! badge clears when the app's `link` request is answered with no next step, or when the
//! connector is removed.

use std::collections::HashMap;

use aio_protocol::catalog::Badge;
use aio_protocol::connector::NEEDS_USER;
use aio_protocol::envelope::Envelope;
use aio_protocol::link::{NeedsUserMessage, RunnerMessage};
use serde::Deserialize;
use serde_json::Value;

use super::Hub;

/// The badge an app gets while one of its accounts needs the user.
pub const NEEDS_USER_BADGE: Badge = Badge::Due;

/// The parts of a `needs_user` event the runner reads. The step stays raw JSON, so a step
/// kind this runner does not know still reaches the clients.
#[derive(Deserialize)]
struct NeedsUserEvent {
    account: String,
    step: Value,
}

/// A connector's answer to `link`, its next step kept raw like an event's.
#[derive(Deserialize)]
struct LinkAnswer {
    #[serde(default)]
    next: Option<NeedsUserEvent>,
}

/// A step waiting for the user, by connector and account.
#[derive(Default)]
pub struct WaitingSteps {
    steps: HashMap<(String, String), WaitingStep>,
}

struct WaitingStep {
    apps: Vec<String>,
    step: Value,
}

impl WaitingSteps {
    /// Records the step; true when it is new or another step than the one waiting, so a
    /// connector that sends the same step again does not notify again.
    fn record(&mut self, connector: &str, account: &str, apps: Vec<String>, step: Value) -> bool {
        let key = (connector.to_owned(), account.to_owned());
        let is_new = self.steps.get(&key).is_none_or(|waiting| waiting.step != step);
        self.steps.insert(key, WaitingStep { apps, step });
        is_new
    }

    /// The user answered and the connector asks the next step: it waits in place of the old
    /// one, without a new notification, since the user is already on it.
    fn advance(&mut self, connector: &str, account: &str, step: Value) {
        if let Some(waiting) = self.steps.get_mut(&(connector.to_owned(), account.to_owned())) {
            waiting.step = step;
        }
    }

    fn clear(&mut self, connector: &str, account: &str) {
        self.steps.remove(&(connector.to_owned(), account.to_owned()));
    }

    fn forget_connector(&mut self, connector: &str) {
        self.steps.retain(|(waiting_connector, _), _| waiting_connector != connector);
    }

    pub fn is_waiting_in(&self, app: &str) -> bool {
        self.steps.values().any(|waiting| waiting.apps.iter().any(|waiting_app| waiting_app == app))
    }
}

impl Hub {
    /// Called for every event a connector sent, once it went to `apps`.
    pub(super) fn connector_event_sent(&mut self, event: &Envelope, apps: Vec<String>) {
        if event.message != NEEDS_USER || apps.is_empty() {
            return;
        }
        let Some(Ok(needs)) = event.body.clone().map(serde_json::from_value::<NeedsUserEvent>) else {
            return eprintln!("aio-runner: {} sent a needs_user event without account and step", event.from);
        };
        if !self.needs_user.record(&event.from, &needs.account, apps.clone(), needs.step.clone()) {
            return;
        }
        eprintln!("aio-runner: {} needs the user for an account", event.from);
        let greeted: Vec<_> = self.clients.iter().filter(|(_, client)| client.greeted).map(|(id, _)| *id).collect();
        for app in apps {
            let message = NeedsUserMessage { app, account: needs.account.clone(), step: needs.step.clone() };
            for connection in &greeted {
                self.send_to_client(*connection, RunnerMessage::NeedsUser(message.clone()));
            }
        }
        self.send_apps_if_changed();
    }

    /// Called for every answer a connector gave to an app's `link` request for `account`.
    pub(super) fn link_answered(&mut self, connector: &str, account: &str, answer: &Envelope) {
        if answer.error.is_some() {
            return;
        }
        let Some(Ok(answer)) = answer.body.clone().map(serde_json::from_value::<LinkAnswer>) else {
            return;
        };
        match answer.next {
            Some(next) => self.needs_user.advance(connector, account, next.step),
            None => {
                self.needs_user.clear(connector, account);
                self.send_apps_if_changed();
            }
        }
    }

    pub(super) fn forget_steps_of(&mut self, connector: &str) {
        self.needs_user.forget_connector(connector);
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn login() -> Value {
        json!({"kind": "login", "fields": [{"name": "username", "label": "User name"}]})
    }

    #[test]
    fn the_same_step_again_is_not_new_and_another_step_is() {
        let mut steps = WaitingSteps::default();
        assert!(steps.record("conn-proton", "me@example.org", vec!["app-mail".into()], login()));
        assert!(!steps.record("conn-proton", "me@example.org", vec!["app-mail".into()], login()));
        let code = json!({"kind": "code", "label": "Two-factor code"});
        assert!(steps.record("conn-proton", "me@example.org", vec!["app-mail".into()], code));
        assert!(steps.is_waiting_in("app-mail"));
        assert!(!steps.is_waiting_in("app-chat"));
    }

    #[test]
    fn an_advanced_step_does_not_notify_again_and_a_clear_ends_the_wait() {
        let mut steps = WaitingSteps::default();
        steps.record("conn-proton", "me@example.org", vec!["app-mail".into()], login());
        let code = json!({"kind": "code", "label": "Two-factor code"});
        steps.advance("conn-proton", "me@example.org", code.clone());
        assert!(!steps.record("conn-proton", "me@example.org", vec!["app-mail".into()], code));
        steps.clear("conn-proton", "other@example.org");
        assert!(steps.is_waiting_in("app-mail"), "another account's clear leaves it");
        steps.clear("conn-proton", "me@example.org");
        assert!(!steps.is_waiting_in("app-mail"));
    }

    #[test]
    fn a_removed_connector_leaves_no_step() {
        let mut steps = WaitingSteps::default();
        steps.record("conn-proton", "a", vec!["app-mail".into()], login());
        steps.record("conn-signal", "b", vec!["app-chat".into()], login());
        steps.forget_connector("conn-proton");
        assert!(!steps.is_waiting_in("app-mail"));
        assert!(steps.is_waiting_in("app-chat"));
    }
}
