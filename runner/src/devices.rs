//! The paired-device list (SPEC 3): only fingerprints in state `active` may connect.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use serde::Deserialize;
use tokio::sync::watch;

/// Fingerprints (lower-case hex SHA-256 of the certificate's DER) allowed to connect.
pub type ActiveDevices = Arc<HashSet<String>>;

// ponytail: polls the file every second; inotify if a second's delay ever matters. One
// second keeps "closed within 2 s" of a removal (SPEC 4) with room to spare.
const POLL_INTERVAL: Duration = Duration::from_secs(1);

#[derive(Deserialize)]
struct Device {
    fingerprint: String,
    state: String,
}

pub fn active_fingerprints(devices_json: &[u8]) -> Result<HashSet<String>, serde_json::Error> {
    let devices: Vec<Device> = serde_json::from_slice(devices_json)?;
    Ok(devices
        .into_iter()
        .filter(|device| device.state == "active")
        .map(|device| device.fingerprint.to_lowercase())
        .collect())
}

/// Reads the list now and again whenever its content changes.
pub fn watch(path: PathBuf) -> watch::Receiver<ActiveDevices> {
    let mut content = std::fs::read(&path).ok();
    let (sender, receiver) = watch::channel(Arc::new(active_in(&path, content.as_deref())));
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(POLL_INTERVAL).await;
            let current = std::fs::read(&path).ok();
            if current == content {
                continue;
            }
            content = current;
            sender.send_replace(Arc::new(active_in(&path, content.as_deref())));
        }
    });
    receiver
}

/// A list that cannot be read lets no device in: a broken file must not open the door.
fn active_in(path: &Path, content: Option<&[u8]>) -> HashSet<String> {
    let Some(content) = content else {
        eprintln!("aio-runner: cannot read {}; no device may connect", path.display());
        return HashSet::new();
    };
    active_fingerprints(content).unwrap_or_else(|error| {
        eprintln!("aio-runner: {} is not a device list ({error}); no device may connect", path.display());
        HashSet::new()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_active_devices() {
        let json = br#"[
            {"name": "desktop", "fingerprint": "AB12", "state": "active", "added": "2026-12-18"},
            {"name": "phone", "fingerprint": "cd34", "state": "waiting", "added": "2026-12-18"}
        ]"#;
        assert_eq!(active_fingerprints(json).unwrap(), HashSet::from(["ab12".to_string()]));
    }

    #[test]
    fn a_broken_list_lets_nobody_in() {
        assert!(active_in(Path::new("devices.json"), Some(b"{not json")).is_empty());
        assert!(active_in(Path::new("devices.json"), None).is_empty());
    }
}
