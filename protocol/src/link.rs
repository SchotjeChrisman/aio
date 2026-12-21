//! The client link: JSON messages over one WebSocket to the runner (SPEC 4). Each message
//! is its own struct, so the client's Dart types are generated per message; the enums add
//! the `type` tag.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::catalog::Badge;
use crate::screen::ScreenDocument;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMessage {
    Hello(HelloMessage),
    Open(OpenMessage),
    Close(CloseMessage),
    Action(ActionMessage),
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RunnerMessage {
    Welcome(WelcomeMessage),
    Apps(AppsMessage),
    Screen(ScreenMessage),
    Patch(PatchMessage),
    Result(ResultMessage),
    NeedsUser(NeedsUserMessage),
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
pub struct HelloMessage {
    pub client_version: String,
    pub protocol: u32,
    pub catalog: u32,
    /// Screens the client has saved, with their versions.
    #[serde(default)]
    pub saved: Vec<SavedScreen>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
pub struct SavedScreen {
    pub screen: String,
    pub version: u64,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
pub struct OpenMessage {
    pub screen: String,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
pub struct CloseMessage {
    pub screen: String,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
pub struct ActionMessage {
    /// UUIDv7, made by the client; the runner applies each id once (Rule 5).
    pub id: String,
    pub screen: String,
    pub action: String,
    #[serde(default)]
    pub params: BTreeMap<String, Value>,
    /// The version of the item the action acts on, for the clash rules.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<u64>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
pub struct WelcomeMessage {
    pub runner_version: String,
    pub protocol: u32,
    /// The protocol major differs: the client draws its own "Update AIO" screen.
    #[serde(default)]
    pub refused: bool,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
pub struct AppsMessage {
    pub apps: Vec<AppEntry>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
pub struct AppEntry {
    pub name: String,
    pub title: String,
    pub glyph: String,
    /// The screen opened when the user opens the app.
    pub start: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub badge: Option<Badge>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
pub struct ScreenMessage {
    /// The client resolves pointers before it reads props, so it takes the document as
    /// plain JSON.
    #[schemars(with = "Value")]
    pub document: ScreenDocument,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
pub struct PatchMessage {
    pub screen: String,
    pub from: u64,
    pub to: u64,
    /// RFC 6902 operations on the document.
    pub operations: Vec<Value>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
pub struct ResultMessage {
    pub id: String,
    pub status: ActionStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// An account of `app` needs the user (SPEC 8.6): the client shows it as a notification;
/// the app's own screen draws the step.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
pub struct NeedsUserMessage {
    /// The app's process name.
    pub app: String,
    pub account: String,
    /// The connector's step as it sent it (`kind` plus its fields).
    pub step: Value,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ActionStatus {
    Done,
    Refused,
    Failed,
    /// Not known whether the outside service applied it (SPEC 7.2).
    Unknown,
}
