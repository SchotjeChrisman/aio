//! The connector's id for a message: its folder's UIDVALIDITY, its UID and the folder, so
//! `mail.message` and `mail.flag` find it again from the id alone.

use crate::error::Error;

const SEPARATOR: char = '.';

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageId {
    pub validity: u32,
    pub uid: u32,
    pub folder: String,
}

impl MessageId {
    /// The folder goes last because its name may hold the separator.
    pub fn encode(&self) -> String {
        format!("{}{SEPARATOR}{}{SEPARATOR}{}", self.validity, self.uid, self.folder)
    }

    pub fn decode(id: &str) -> Result<Self, Error> {
        let invalid = || Error::Invalid(format!("message id {id}"));
        let mut parts = id.splitn(3, SEPARATOR);
        let validity = parts.next().and_then(|part| part.parse().ok()).ok_or_else(invalid)?;
        let uid = parts.next().and_then(|part| part.parse().ok()).ok_or_else(invalid)?;
        let folder = parts.next().filter(|folder| !folder.is_empty()).ok_or_else(invalid)?;
        Ok(MessageId { validity, uid, folder: folder.into() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_id_survives_a_round_trip_with_dots_in_the_folder() {
        let id = MessageId { validity: 1797595939, uid: 42, folder: "Archive.2026/Dec".into() };
        assert_eq!(id.encode(), "1797595939.42.Archive.2026/Dec");
        assert_eq!(MessageId::decode(&id.encode()).unwrap(), id);
    }

    #[test]
    fn malformed_ids_are_invalid() {
        for id in ["", "1", "1.2", "1.2.", "x.2.INBOX", "1.-2.INBOX"] {
            assert!(matches!(MessageId::decode(id), Err(Error::Invalid(_))), "{id}");
        }
    }
}
