//! Actions from clients, applied once (SPEC 7.2, Rule 5): recorded before they are
//! forwarded to the screen's app, and every arrival of an id gets the one stored result.
//! A secret action (SPEC 5.3) is recorded without its params.

use std::collections::{HashMap, HashSet};

use aio_protocol::envelope::{Envelope, RUNNER};
use aio_protocol::link::{ActionMessage, ActionStatus, ResultMessage, RunnerMessage};
use aio_protocol::process::{ActionDeclaration, ActionRequest, Effect};
use serde_json::json;

use super::routing::{PendingKey, PendingRequest};
use super::{Hub, new_id, now_ms};
use crate::BoxError;
use crate::action_outcome::{Ending, settle};
use crate::action_store::{ActionStore, Arrival, StoredAction};
use crate::client_link::ConnectionId;
use crate::screens::app_of;

const ACTION: &str = "action";

pub struct ActionsInFlight {
    store: ActionStore,
    running: HashMap<String, RunningAction>,
    /// Recovered at start, waiting for their app to register.
    replays: Vec<StoredAction>,
}

struct RunningAction {
    app: String,
    /// Until the app's declaration is known, the runner assumes the worst: a change.
    effect: Effect,
    /// Connections waiting for the result.
    waiters: Vec<ConnectionId>,
    connector_crashed: bool,
}

impl RunningAction {
    fn new(app: String, waiters: Vec<ConnectionId>) -> Self {
        Self { app, effect: Effect::Change, waiters, connector_crashed: false }
    }
}

impl ActionsInFlight {
    pub fn recover(store: ActionStore, now_ms: i64) -> Result<Self, BoxError> {
        let replays = store.recover(now_ms)?;
        if !replays.is_empty() {
            eprintln!("aio-runner: {} unfinished actions will be forwarded again", replays.len());
        }
        let running = replays
            .iter()
            .map(|action| (action.id.clone(), RunningAction::new(app_of(&action.screen), Vec::new())))
            .collect();
        Ok(Self { store, running, replays })
    }

    /// A connector stopped while these apps waited on it: their running changes may have
    /// reached the outside service.
    pub fn connector_crashed_under(&mut self, apps: &HashSet<String>) {
        for action in self.running.values_mut().filter(|action| apps.contains(&action.app)) {
            action.connector_crashed = true;
        }
    }
}

impl Hub {
    pub(super) fn receive_action(&mut self, connection: ConnectionId, message: ActionMessage) {
        // Ids are compared as text, so "ABC…" and "abc…" would apply one action twice (Rule 5).
        if !is_canonical_uuid_v7(&message.id) {
            let result = ResultMessage {
                id: message.id,
                status: ActionStatus::Refused,
                reason: Some("an action id is a lower-case UUIDv7".into()),
            };
            return self.send_to_client(connection, RunnerMessage::Result(result));
        }
        // An action of an app that has not registered yet is refused right after it is
        // recorded; its params may still be a secret, so they are not kept either.
        let declaration = self.declaration_of(&app_of(&message.screen), &message.action);
        let is_secret = declaration.is_none_or(|declared| declared.secret);
        match self.actions.store.receive(&message, is_secret, now_ms()) {
            Err(error) => {
                eprintln!("aio-runner: cannot record action {}: {error}", message.id);
                let result = ResultMessage {
                    id: message.id,
                    status: ActionStatus::Failed,
                    reason: Some("the runner could not record it".into()),
                };
                self.send_to_client(connection, RunnerMessage::Result(result));
            }
            Ok(Arrival::Finished(result)) => self.send_to_client(connection, RunnerMessage::Result(result)),
            Ok(Arrival::InProgress) => match self.actions.running.get_mut(&message.id) {
                Some(running) => running.waiters.push(connection),
                None => {
                    eprintln!("aio-runner: action {} is unfinished in the store but not running", message.id);
                    let result = ResultMessage {
                        id: message.id,
                        status: ActionStatus::Unknown,
                        reason: Some("the runner lost track of it".into()),
                    };
                    self.send_to_client(connection, RunnerMessage::Result(result));
                }
            },
            Ok(Arrival::New) => {
                let running = RunningAction::new(app_of(&message.screen), vec![connection]);
                self.actions.running.insert(message.id.clone(), running);
                self.forward_action(StoredAction::from(&message));
            }
        }
    }

    pub(super) fn replay_actions_of(&mut self, app: &str) {
        let replays: Vec<StoredAction> =
            self.actions.replays.extract_if(.., |action| app_of(&action.screen) == app).collect();
        for action in replays {
            self.forward_action(action);
        }
    }

    /// The declaration of `action` from `app`'s last registration, kept while it restarts.
    fn declaration_of(&self, app: &str, action: &str) -> Option<ActionDeclaration> {
        let registration = self.processes.get(app)?.registration.as_ref()?.app.as_ref()?;
        registration.actions.iter().find(|declared| declared.name == action).cloned()
    }

    fn has_registered(&self, app: &str) -> bool {
        self.processes.get(app).is_some_and(|entry| entry.registration.is_some())
    }

    fn forward_action(&mut self, action: StoredAction) {
        let app = app_of(&action.screen);
        let declaration = match self.declaration_of(&app, &action.action) {
            Some(declaration) if self.is_up(&app) => declaration,
            None if self.has_registered(&app) => {
                return self.finish_action(&action.id, ActionStatus::Refused, "no such action");
            }
            _ => return self.finish_action(&action.id, ActionStatus::Failed, &format!("{app} is not running")),
        };
        if let Some(running) = self.actions.running.get_mut(&action.id) {
            running.effect = declaration.effect;
        }
        if let Err(error) = self.actions.store.mark_forwarded(&action.id) {
            // Still `received`, which a restart forwards again just the same.
            eprintln!("aio-runner: cannot mark action {} forwarded: {error}", action.id);
        }
        let body = ActionRequest { id: action.id.clone(), action: action.action, params: action.params, base: action.base };
        let mut request = Envelope::request(new_id(), &app, ACTION, json!(body));
        request.from = RUNNER.into();
        let key = PendingKey { target: app.clone(), id: request.id.clone() };
        self.pending.insert(key.clone(), PendingRequest::Action { action_id: action.id });
        self.expire_after(key, declaration.timeout);
        self.deliver(&app, request);
    }

    pub(super) fn action_answered(&mut self, action_id: &str, response: Envelope) {
        let ending = match (response.error, response.body) {
            (Some(error), _) => Ending::Error(error),
            (None, Some(body)) => serde_json::from_value(body).map_or(Ending::Malformed, Ending::Answered),
            (None, None) => Ending::Malformed,
        };
        self.settle_action(action_id, ending);
    }

    pub(super) fn settle_action(&mut self, action_id: &str, ending: Ending) {
        let (effect, connector_crashed) = self
            .actions
            .running
            .get(action_id)
            .map_or((Effect::Change, false), |running| (running.effect, running.connector_crashed));
        let (status, reason) = settle(effect, ending, connector_crashed);
        self.store_and_send_result(ResultMessage { id: action_id.to_owned(), status, reason });
    }

    fn finish_action(&mut self, action_id: &str, status: ActionStatus, reason: &str) {
        self.store_and_send_result(ResultMessage { id: action_id.to_owned(), status, reason: Some(reason.to_owned()) });
    }

    fn store_and_send_result(&mut self, result: ResultMessage) {
        if let Err(error) = self.actions.store.finish(&result) {
            // The row stays unfinished, so a restart forwards it again; the connector's own
            // record of the id keeps that from applying it twice (SPEC 7.2).
            eprintln!("aio-runner: cannot store the result of action {}: {error}", result.id);
        }
        let waiters = self.actions.running.remove(&result.id).map(|running| running.waiters).unwrap_or_default();
        for connection in waiters {
            self.send_to_client(connection, RunnerMessage::Result(result.clone()));
        }
    }
}

fn is_canonical_uuid_v7(id: &str) -> bool {
    uuid::Uuid::try_parse(id).is_ok_and(|uuid| uuid.get_version_num() == 7 && uuid.hyphenated().to_string() == id)
}
