//! A first-device code made on the console (`aio-unlock setup` or `pair-code`) reaches the
//! running service through a root-only file in the run folder (tmpfs), which the service takes
//! over and deletes. The service need not be running when the code is made.

use std::io;
use std::path::Path;
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

use crate::pairing::{CodeKind, PairingCode};
use crate::{files, utc};

#[derive(Serialize, Deserialize)]
struct WaitingCode {
    code: String,
    expires_at_ms: u64,
}

pub fn write(path: &Path, code: &PairingCode) -> io::Result<()> {
    let waiting = WaitingCode {
        code: code.code.clone(),
        expires_at_ms: utc::millis_since_epoch(code.expires_at),
    };
    files::write_json(path, &waiting, files::PRIVATE)
}

/// The waiting code, if there is one still valid; the file is gone afterwards either way.
pub fn take(path: &Path, now: SystemTime) -> Result<Option<PairingCode>, String> {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("cannot read {}: {error}", path.display())),
    };
    std::fs::remove_file(path)
        .map_err(|error| format!("cannot remove {}: {error}", path.display()))?;
    let waiting: WaitingCode = serde_json::from_slice(&bytes)
        .map_err(|error| format!("{} is not a pairing code: {error}", path.display()))?;
    let code = PairingCode::new(
        waiting.code,
        CodeKind::FirstDevice,
        utc::from_millis(waiting.expires_at_ms),
    );
    Ok(code.accepts_pairing(now).then_some(code))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn a_written_code_is_taken_once_and_only_while_valid() {
        let path =
            std::env::temp_dir().join(format!("aio-unlock-code-{}.json", std::process::id()));
        let now = utc::from_millis(1_797_811_200_000);
        let code = PairingCode::random(CodeKind::FirstDevice, now, Duration::from_secs(600));
        write(&path, &code).unwrap();
        let taken = take(&path, now).unwrap().unwrap();
        assert_eq!(
            (taken.code.as_str(), taken.kind),
            (code.code.as_str(), CodeKind::FirstDevice)
        );
        assert!(take(&path, now).unwrap().is_none());

        write(&path, &code).unwrap();
        assert!(
            take(&path, now + Duration::from_secs(600))
                .unwrap()
                .is_none()
        );
        assert!(!path.exists());
    }
}
