//! `keychain.json`: every secret, keyed by process name, then by key (SPEC 1, Rule 4).
//! A process can only read and write keys under its own name, because the name comes from
//! its socket, never from the request.

use std::io::ErrorKind;
use std::path::Path;

use serde_json::{Map, Value};

use crate::atomic_file::write_atomically;
use crate::json_error_for_log;

pub fn secret(keychain_file: &Path, process: &str, key: &str) -> Result<Option<Value>, String> {
    let keychain = read_keychain(keychain_file)?;
    Ok(keychain.get(process).and_then(|entries| entries.get(key)).cloned())
}

/// Sets `key` among `process`'s entries, leaving every other entry as it was.
pub fn put_secret(keychain_file: &Path, process: &str, key: &str, value: Value) -> Result<(), String> {
    let mut keychain = read_keychain(keychain_file)?;
    let entries = keychain.entry(process).or_insert_with(|| Value::Object(Map::new()));
    let Value::Object(entries) = entries else {
        return Err(format!("{}: the entry of {process} is not an object", keychain_file.display()));
    };
    entries.insert(key.to_owned(), value);
    let content = serde_json::to_vec(&keychain).expect("JSON values always serialise");
    write_atomically(keychain_file, &content)
        .map_err(|error| format!("cannot write {}: {error}", keychain_file.display()))
}

/// The whole keychain; a missing file is an empty one. A file that is not a JSON object is
/// an error, so a put never overwrites secrets it could not read.
fn read_keychain(keychain_file: &Path) -> Result<Map<String, Value>, String> {
    let content = match std::fs::read(keychain_file) {
        Ok(content) => content,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Map::new()),
        Err(error) => return Err(format!("cannot read {}: {error}", keychain_file.display())),
    };
    serde_json::from_slice(&content)
        .map_err(|error| format!("{} is not a JSON object: {}", keychain_file.display(), json_error_for_log(&error)))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn keychain_file() -> std::path::PathBuf {
        std::env::temp_dir().join(format!("aio-keychain-{}.json", uuid::Uuid::now_v7()))
    }

    #[test]
    fn answers_only_from_the_asking_process_entries() {
        let file = keychain_file();
        std::fs::write(&file, r#"{"conn-proton": {"imap": "s3cret"}, "app-mail": {}}"#).unwrap();
        assert_eq!(secret(&file, "conn-proton", "imap"), Ok(Some(Value::from("s3cret"))));
        assert_eq!(secret(&file, "app-mail", "imap"), Ok(None));
        assert_eq!(secret(&file, "app-unknown", "imap"), Ok(None));
        std::fs::remove_file(&file).unwrap();
        assert_eq!(secret(&file, "conn-proton", "imap"), Ok(None));
    }

    #[test]
    fn a_put_changes_only_the_putting_process_entry() {
        let file = keychain_file();
        std::fs::write(&file, r#"{"conn-proton": {"imap": "old", "kept": 1}, "app-mail": {"imap": "mine"}}"#).unwrap();
        put_secret(&file, "conn-proton", "imap", json!("new")).unwrap();
        put_secret(&file, "conn-signal", "session", json!({"id": 7})).unwrap();
        let keychain: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        assert_eq!(
            keychain,
            json!({
                "conn-proton": {"imap": "new", "kept": 1},
                "app-mail": {"imap": "mine"},
                "conn-signal": {"session": {"id": 7}}
            })
        );
        std::fs::remove_file(&file).unwrap();
    }

    #[test]
    fn a_put_starts_a_missing_keychain_and_never_overwrites_an_unreadable_one() {
        let file = keychain_file();
        put_secret(&file, "conn-proton", "imap", json!("s3cret")).unwrap();
        assert_eq!(secret(&file, "conn-proton", "imap"), Ok(Some(json!("s3cret"))));
        std::fs::write(&file, "not json").unwrap();
        assert!(put_secret(&file, "conn-proton", "imap", json!("x")).is_err());
        assert_eq!(std::fs::read(&file).unwrap(), b"not json");
        std::fs::remove_file(&file).unwrap();
    }
}
