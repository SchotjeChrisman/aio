//! The mail connector contract (SPEC 8.1): the requests an app of kind `mail` sends its
//! connector, and their answers. Every call carries `account`.

use serde::{Deserialize, Serialize};

use crate::link::ActionStatus;

pub const FOLDERS: &str = "mail.folders";
pub const SYNC: &str = "mail.sync";
pub const MESSAGE: &str = "mail.message";
pub const FLAG: &str = "mail.flag";
/// Event, connector to app, with [`MailChanged`]: something in a folder changed; it
/// carries no content, the app syncs with its cursor.
pub const CHANGED: &str = "mail.changed";

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct FoldersRequest {
    pub account: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Folders {
    pub folders: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct SyncRequest {
    pub account: String,
    pub folder: String,
    /// Absent on the first sync.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct SyncChanges {
    /// New messages and messages whose flags changed, as whole headers.
    pub changed: Vec<MailHeader>,
    /// Ids no longer in the folder.
    pub removed: Vec<String>,
    /// The cursor's history was lost (the folder was rebuilt): drop everything of this
    /// folder and keep `changed` as its whole content.
    #[serde(default)]
    pub reset: bool,
    pub cursor: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct MailHeader {
    /// The connector's id for the message, stable while the folder is.
    pub id: String,
    pub folder: String,
    /// The Message-ID header, without angle brackets; threads are built from it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub in_reply_to: Option<String>,
    #[serde(default)]
    pub references: Vec<String>,
    pub from: MailAddress,
    #[serde(default)]
    pub to: Vec<MailAddress>,
    #[serde(default)]
    pub cc: Vec<MailAddress>,
    pub subject: String,
    /// RFC 3339.
    pub date: String,
    pub seen: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct MailAddress {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub address: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct MessageRequest {
    pub account: String,
    pub id: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct MailMessage {
    pub header: MailHeader,
    /// The plain text part, or text made from the HTML part when there is none.
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
}

/// The answer to a change (`mail.flag`): `done`, or `unknown` when an earlier try with the
/// same id started and never recorded its end (SPEC 7.2).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ChangeResult {
    pub status: ActionStatus,
}

/// Marks a message read or unread. `action` is the client's action id, the connector's
/// idempotency key (SPEC 7.2).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct FlagRequest {
    pub account: String,
    pub action: String,
    pub id: String,
    pub seen: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct MailChanged {
    pub account: String,
    pub folder: String,
}
