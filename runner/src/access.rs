//! Who may talk to whom (SPEC 5.2): an app calls only connectors that serve its kind, and a
//! connector answers and sends events only to apps of its kind.

use aio_protocol::process::{Manifest, ProcessKind};

/// May `caller` send a request to `callee`?
pub fn may_call(caller: &Manifest, callee: &Manifest) -> bool {
    caller.kind == ProcessKind::App
        && callee.kind == ProcessKind::Connector
        && caller.app_kind.is_some()
        && caller.app_kind == callee.serves
}

/// Does `connector` serve apps of `app`'s kind?
pub fn serves(connector: &Manifest, app: &Manifest) -> bool {
    may_call(app, connector)
}

/// May `sender` send an event addressed to `receiver`?
pub fn may_send_event(sender: &Manifest, receiver: &Manifest) -> bool {
    may_call(sender, receiver) || serves(sender, receiver)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest(name: &str, kind: ProcessKind, app_kind: Option<&str>, serves: Option<&str>) -> Manifest {
        Manifest {
            name: name.into(),
            kind,
            app_kind: app_kind.map(String::from),
            serves: serves.map(String::from),
            command: vec!["./run".into()],
            protocol: 1,
        }
    }

    #[test]
    fn an_app_calls_only_connectors_of_its_kind() {
        let mail = manifest("app-mail", ProcessKind::App, Some("mail"), None);
        let proton = manifest("conn-proton", ProcessKind::Connector, None, Some("mail"));
        let signal = manifest("conn-signal", ProcessKind::Connector, None, Some("chat"));
        let notes = manifest("app-notes", ProcessKind::App, Some("notes"), None);
        assert!(may_call(&mail, &proton));
        assert!(!may_call(&mail, &signal));
        assert!(!may_call(&mail, &notes));
        assert!(!may_call(&proton, &mail), "a connector never sends requests");
    }

    #[test]
    fn a_connector_sends_events_only_to_apps_it_serves() {
        let mail = manifest("app-mail", ProcessKind::App, Some("mail"), None);
        let chat = manifest("app-chat", ProcessKind::App, Some("chat"), None);
        let proton = manifest("conn-proton", ProcessKind::Connector, None, Some("mail"));
        assert!(may_send_event(&proton, &mail));
        assert!(!may_send_event(&proton, &chat));
        assert!(!may_send_event(&mail, &chat));
    }

    #[test]
    fn missing_kinds_match_nothing() {
        let app = manifest("app-x", ProcessKind::App, None, None);
        let connector = manifest("conn-x", ProcessKind::Connector, None, None);
        assert!(!may_call(&app, &connector));
    }
}
