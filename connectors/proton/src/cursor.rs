//! The sync cursor an app keeps for a folder. The app treats it as an opaque string.

use serde::{Deserialize, Serialize};

use crate::error::Error;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Cursor {
    /// The folder's UIDVALIDITY; a different one means the folder was rebuilt.
    pub validity: u32,
    /// The highest UID the app has been given.
    pub highest_uid: u32,
    /// HIGHESTMODSEQ at that sync, when the server offers CONDSTORE.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modseq: Option<u64>,
    /// Without QRESYNC: the stored UIDs and flags the next sync compares against.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<String>,
}

impl Cursor {
    pub fn encode(&self) -> String {
        serde_json::to_string(self).expect("a cursor serialises")
    }

    pub fn decode(cursor: &str) -> Result<Self, Error> {
        serde_json::from_str(cursor).map_err(|_| Error::Invalid("the sync cursor is not one of this connector's".into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cursor_survives_a_round_trip() {
        let cursor = Cursor { validity: 9, highest_uid: 15, modseq: Some(4), snapshot: None };
        assert_eq!(Cursor::decode(&cursor.encode()).unwrap(), cursor);
        assert!(matches!(Cursor::decode("not a cursor"), Err(Error::Invalid(_))));
    }
}
