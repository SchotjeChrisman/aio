use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Badge, LabelledValue};
use crate::screen::Bound;

/// A Home widget's face: app, a big value with its unit, and a line under it. It sends
/// `press`.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WidgetProps {
    pub app: String,
    pub title: Bound<String>,
    pub value: Bound<String>,
    pub unit: Bound<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<Bound<String>>,
}

/// It sends `press`.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AppTileProps {
    pub app: String,
    pub label: Bound<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub badge: Option<Bound<Badge>>,
}

/// `selected` marks the thread open beside the list on the desktop.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MailRowProps {
    pub sender: Bound<String>,
    pub subject: Bound<String>,
    pub time: Bound<String>,
    pub unread: Bound<bool>,
    #[serde(default)]
    pub selected: Bound<bool>,
}

/// Leads with the avatar of `person` if given, else with the glyph of `app` if given. It
/// sends `press`.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ListRowProps {
    pub title: Bound<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<Bound<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub person: Option<Bound<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app: Option<String>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionRowAction {
    Remove,
    Add,
}

/// A choice to add or remove, such as a widget in "Edit widgets"; the action sends
/// `press`.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct OptionRowProps {
    pub app: String,
    pub title: Bound<String>,
    pub subtitle: Bound<String>,
    pub action: OptionRowAction,
    pub action_label: Bound<String>,
}

/// One mail of a thread. `body` is sanitised HTML; remote images stay blocked until
/// the user taps "Load images" on that mail. Its attachments are its children.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MailProps {
    pub sender: Bound<String>,
    pub address: Bound<String>,
    pub recipients: Bound<String>,
    pub time: Bound<String>,
    pub body: Bound<String>,
    #[serde(default)]
    pub own: Bound<bool>,
}

/// `size` is already written out ("240 KB"); pressing it sends `open`.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AttachmentProps {
    pub name: Bound<String>,
    pub size: Bound<String>,
}

/// Collapsed behind `show_label` ("Show quoted text") until opened, then behind
/// `hide_label`.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct QuotedTextProps {
    pub show_label: Bound<String>,
    pub hide_label: Bound<String>,
    pub text: Bound<String>,
}

/// A titled card; its rows are its children.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CardProps {
    pub title: Bound<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<Bound<String>>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EventRowProps {
    pub time: Bound<String>,
    pub title: Bound<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<Bound<String>>,
    #[serde(default)]
    pub free: Bound<bool>,
}

/// "Open tasks: 7 of 12, 2 due this week"; `due` marks the detail as due.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MetricProps {
    pub label: Bound<String>,
    pub value: Bound<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub of: Option<Bound<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<Bound<String>>,
    #[serde(default)]
    pub due: Bound<bool>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DetailsProps {
    pub rows: Bound<Vec<LabelledValue>>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TableProps {
    pub columns: Bound<Vec<String>>,
    pub rows: Bound<Vec<Vec<String>>>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageStatus {
    Sent,
    Read,
    Waiting,
    Failed,
}

/// `status` shows on the user's own messages only; a failed one sends `retry`.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessageProps {
    pub text: Bound<String>,
    pub time: Bound<String>,
    #[serde(default)]
    pub mine: Bound<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<Bound<MessageStatus>>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DaySeparatorProps {
    pub text: Bound<String>,
}

/// `file` is a file id the client fetches through the runner; never a URL.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ImageProps {
    pub file: Bound<String>,
    pub description: Bound<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<Bound<String>>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EmptyStateProps {
    pub title: Bound<String>,
    pub text: Bound<String>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LoadingRowsProps {}
