//! `keychain.json`: every secret, keyed by process name, then by key (SPEC 1, Rule 4).
//! A process can only ask for keys under its own name, because the name comes from its
//! socket, never from the request.

use std::io::ErrorKind;
use std::path::Path;

use serde_json::Value;

use crate::json_error_for_log;

pub fn secret(keychain_file: &Path, process: &str, key: &str) -> Result<Option<Value>, String> {
    let content = match std::fs::read(keychain_file) {
        Ok(content) => content,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("cannot read {}: {error}", keychain_file.display())),
    };
    let keychain: Value = serde_json::from_slice(&content)
        .map_err(|error| format!("{} is not valid JSON: {}", keychain_file.display(), json_error_for_log(&error)))?;
    Ok(keychain.get(process).and_then(|entries| entries.get(key)).cloned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_only_from_the_asking_process_entries() {
        let file = std::env::temp_dir().join(format!("aio-keychain-{}.json", uuid::Uuid::now_v7()));
        std::fs::write(&file, r#"{"conn-proton": {"imap": "s3cret"}, "app-mail": {}}"#).unwrap();
        assert_eq!(secret(&file, "conn-proton", "imap"), Ok(Some(Value::from("s3cret"))));
        assert_eq!(secret(&file, "app-mail", "imap"), Ok(None));
        assert_eq!(secret(&file, "app-unknown", "imap"), Ok(None));
        std::fs::remove_file(&file).unwrap();
        assert_eq!(secret(&file, "conn-proton", "imap"), Ok(None));
    }
}
