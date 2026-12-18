//! Whether a `processes/<name>/manifest.json` describes a process the runner may start.

use aio_protocol::envelope::PROTOCOL_VERSION;
use aio_protocol::process::{Manifest, ProcessKind};

pub fn check_manifest(folder_name: &str, manifest: &Manifest) -> Result<(), String> {
    if manifest.name != folder_name {
        return Err(format!("its name {} is not its folder's name", manifest.name));
    }
    if manifest.protocol != PROTOCOL_VERSION {
        return Err(format!("it speaks protocol {}, the runner {PROTOCOL_VERSION}", manifest.protocol));
    }
    if manifest.command.is_empty() {
        return Err("its command is empty".into());
    }
    match manifest.kind {
        ProcessKind::App if manifest.app_kind.is_none() => Err("an app needs app_kind".into()),
        ProcessKind::Connector if manifest.serves.is_none() => Err("a connector needs serves".into()),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mail_app() -> Manifest {
        Manifest {
            name: "app-mail".into(),
            kind: ProcessKind::App,
            app_kind: Some("mail".into()),
            serves: None,
            command: vec!["./app-mail".into()],
            protocol: 1,
        }
    }

    #[test]
    fn accepts_a_complete_manifest() {
        assert_eq!(check_manifest("app-mail", &mail_app()), Ok(()));
    }

    #[test]
    fn refuses_wrong_name_protocol_command_and_kind() {
        assert!(check_manifest("app-other", &mail_app()).is_err());
        assert!(check_manifest("app-mail", &Manifest { protocol: 2, ..mail_app() }).is_err());
        assert!(check_manifest("app-mail", &Manifest { command: vec![], ..mail_app() }).is_err());
        assert!(check_manifest("app-mail", &Manifest { app_kind: None, ..mail_app() }).is_err());
        let connector = Manifest { name: "conn-x".into(), kind: ProcessKind::Connector, app_kind: None, ..mail_app() };
        assert!(check_manifest("conn-x", &connector).is_err());
    }
}
