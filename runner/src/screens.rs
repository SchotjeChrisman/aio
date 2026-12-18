//! The screens clients have open: who has each one, the last document, and its version
//! (SPEC 4, 5.4). The runner numbers each screen's documents 1, 2, 3 ... per run, asks the
//! app once however many connections have a screen open, and sends each change as a patch.

use std::collections::HashMap;

use aio_protocol::link::{PatchMessage, RunnerMessage, ScreenMessage};
use aio_protocol::screen::ScreenDocument;
use serde_json::Value;

use crate::client_link::ConnectionId;

/// The app that draws a screen: "mail/thread/42" belongs to `app-mail`.
pub fn app_of(screen: &str) -> String {
    let app = screen.split('/').next().unwrap_or_default();
    format!("app-{app}")
}

#[derive(Debug, PartialEq)]
pub enum OpenStep {
    /// The screen is known: send it to the new viewer.
    Send(RunnerMessage),
    /// Nobody had it open: ask its app for it.
    AskApp,
    /// Its app has been asked already.
    Wait,
}

#[derive(Default)]
pub struct ScreenTable {
    screens: HashMap<String, OpenScreen>,
}

#[derive(Default)]
struct OpenScreen {
    last: Option<LastDocument>,
    /// The app has been asked for the document and has not answered.
    asked: bool,
    /// Each viewer, with the version it has (0: none yet).
    viewers: HashMap<ConnectionId, u64>,
}

struct LastDocument {
    document: ScreenDocument,
    json: Value,
}

impl ScreenTable {
    pub fn open(&mut self, screen: &str, viewer: ConnectionId) -> OpenStep {
        let open = self.screens.entry(screen.to_owned()).or_default();
        if let Some(last) = &open.last {
            open.viewers.insert(viewer, last.document.version);
            return OpenStep::Send(full(&last.document));
        }
        open.viewers.insert(viewer, 0);
        if open.asked {
            return OpenStep::Wait;
        }
        open.asked = true;
        OpenStep::AskApp
    }

    /// The app could not be asked or did not answer; the next ask may try again.
    pub fn ask_failed(&mut self, screen: &str) {
        if let Some(open) = self.screens.get_mut(screen) {
            open.asked = false;
        }
    }

    /// Screens of `app` that viewers wait on and that nobody has asked for yet, now marked
    /// asked: after the app (re)registers it must be asked for each of them.
    pub fn take_unasked_of(&mut self, app: &str) -> Vec<String> {
        self.screens
            .iter_mut()
            .filter(|(screen, open)| !open.asked && app_of(screen) == app)
            .map(|(screen, open)| {
                open.asked = true;
                screen.clone()
            })
            .collect()
    }

    /// Marks every screen of `app` as not asked, for when the app stops.
    pub fn forget_asks_of(&mut self, app: &str) {
        for (screen, open) in &mut self.screens {
            if app_of(screen) == app {
                open.asked = false;
            }
        }
    }

    /// A document from the app, the answer to an ask or an update. Returns the message for
    /// each viewer: a patch for those that have the previous version, the full screen for
    /// the others; nothing when the screen is not open or did not change.
    pub fn accept(&mut self, mut document: ScreenDocument) -> Vec<(ConnectionId, RunnerMessage)> {
        let Some(open) = self.screens.get_mut(&document.screen) else {
            return Vec::new();
        };
        open.asked = false;
        let previous_version = open.last.as_ref().map_or(0, |last| last.document.version);
        document.version = previous_version;
        if open.last.as_ref().is_some_and(|last| last.document == document) {
            return Vec::new();
        }
        document.version = previous_version + 1;
        let json = serde_json::to_value(&document).expect("a screen document always serialises");
        let operations: Option<Vec<Value>> = open.last.as_ref().map(|last| {
            json_patch::diff(&last.json, &json)
                .0
                .iter()
                .map(|operation| serde_json::to_value(operation).expect("a patch operation always serialises"))
                .collect()
        });
        let messages = open
            .viewers
            .iter_mut()
            .map(|(viewer, has)| {
                let message = match &operations {
                    Some(operations) if *has == previous_version => RunnerMessage::Patch(PatchMessage {
                        screen: document.screen.clone(),
                        from: previous_version,
                        to: document.version,
                        operations: operations.clone(),
                    }),
                    _ => full(&document),
                };
                *has = document.version;
                (*viewer, message)
            })
            .collect();
        open.last = Some(LastDocument { document, json });
        messages
    }

    /// Returns true when the last viewer left, so the app is told `screen.close`.
    pub fn close(&mut self, screen: &str, viewer: ConnectionId) -> bool {
        let Some(open) = self.screens.get_mut(screen) else {
            return false;
        };
        if open.viewers.remove(&viewer).is_none() || !open.viewers.is_empty() {
            return false;
        }
        self.screens.remove(screen);
        true
    }

    /// Closes every screen `viewer` has open; returns those it was the last viewer of.
    pub fn close_all(&mut self, viewer: ConnectionId) -> Vec<String> {
        let screens: Vec<String> = self.screens.keys().cloned().collect();
        screens.into_iter().filter(|screen| self.close(screen, viewer)).collect()
    }
}

fn full(document: &ScreenDocument) -> RunnerMessage {
    RunnerMessage::Screen(ScreenMessage { document: document.clone() })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn document(title: &str) -> ScreenDocument {
        serde_json::from_value(serde_json::json!({
            "screen": "mail/inbox", "version": 99, "catalog": 1, "root": "page",
            "state": {"title": title}, "elements": {}
        }))
        .unwrap()
    }

    fn version_of(message: &RunnerMessage) -> u64 {
        match message {
            RunnerMessage::Screen(screen) => screen.document.version,
            RunnerMessage::Patch(patch) => patch.to,
            other => panic!("not a screen message: {other:?}"),
        }
    }

    #[test]
    fn the_app_is_asked_once_and_versions_count_from_one() {
        let mut table = ScreenTable::default();
        assert_eq!(table.open("mail/inbox", 1), OpenStep::AskApp);
        assert_eq!(table.open("mail/inbox", 2), OpenStep::Wait);
        let sent = table.accept(document("Inbox"));
        assert_eq!(sent.len(), 2);
        assert!(sent.iter().all(|(_, message)| matches!(message, RunnerMessage::Screen(_)) && version_of(message) == 1));
        assert!(matches!(table.open("mail/inbox", 3), OpenStep::Send(RunnerMessage::Screen(_))));
    }

    #[test]
    fn a_change_is_a_patch_and_no_change_is_nothing() {
        let mut table = ScreenTable::default();
        table.open("mail/inbox", 1);
        table.accept(document("Inbox"));
        assert!(table.accept(document("Inbox")).is_empty());
        let sent = table.accept(document("Inbox (1)"));
        let [(1, RunnerMessage::Patch(patch))] = sent.as_slice() else { panic!("expected one patch: {sent:?}") };
        assert_eq!((patch.from, patch.to), (1, 2));
        assert!(patch.operations.iter().any(|operation| operation["path"] == "/state/title"));
    }

    #[test]
    fn a_viewer_without_the_previous_version_gets_the_full_screen() {
        let mut table = ScreenTable::default();
        table.open("mail/inbox", 1);
        table.accept(document("Inbox"));
        table.screens.get_mut("mail/inbox").unwrap().viewers.insert(2, 0);
        let sent = table.accept(document("Inbox (1)"));
        let to_2 = &sent.iter().find(|(viewer, _)| *viewer == 2).unwrap().1;
        assert!(matches!(to_2, RunnerMessage::Screen(_)));
    }

    #[test]
    fn closing_tells_when_the_last_viewer_left() {
        let mut table = ScreenTable::default();
        table.open("mail/inbox", 1);
        table.open("mail/inbox", 2);
        assert!(!table.close("mail/inbox", 1));
        assert!(!table.close("mail/inbox", 1), "closing twice is not a second close");
        assert_eq!(table.close_all(2), vec!["mail/inbox".to_string()]);
        assert!(table.accept(document("late")).is_empty());
    }

    #[test]
    fn screens_belong_to_the_app_named_first() {
        assert_eq!(app_of("mail/thread/42"), "app-mail");
        assert_eq!(app_of("home"), "app-home");
    }
}
