//! What a process tells the runner about itself, and the bodies the runner and an app
//! exchange (SPEC 5.2, 5.3, 5.6).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::link::ActionStatus;
use crate::screen::ScreenDocument;

/// `manifest.json` in `processes/<name>/`; the process name is the folder name.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Manifest {
    pub name: String,
    pub kind: ProcessKind,
    /// For an app: the kind of connector it may call ("mail").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app_kind: Option<String>,
    /// For a connector: the kind of app it serves ("mail").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub serves: Option<String>,
    /// Run from the process's folder.
    pub command: Vec<String>,
    pub protocol: u32,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProcessKind {
    App,
    Connector,
    Agent,
    Search,
}

/// The body of `register`, the first request a process sends.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Register {
    pub name: String,
    pub version: String,
    pub protocol: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app: Option<AppRegistration>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub connector: Option<ConnectorRegistration>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct AppRegistration {
    /// Shown in the drawer and the sidebar ("Mail").
    pub title: String,
    /// A name from the client's glyph set; an unknown one draws a plain tile.
    pub glyph: String,
    /// The screen a client opens when the user opens the app ("mail/inbox").
    pub start: String,
    pub actions: Vec<ActionDeclaration>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ConnectorRegistration {
    pub accounts: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ActionDeclaration {
    pub name: String,
    pub effect: Effect,
    #[serde(default)]
    pub queueable: bool,
    #[serde(default = "Clash::default_for_declaration")]
    pub clash: Clash,
    /// Seconds; the runner answers `timeout` after it.
    #[serde(default = "default_action_timeout")]
    pub timeout: u32,
    /// A JSON schema of the params.
    #[serde(default)]
    pub params: Value,
    /// For a change: the read action that lays out its confirm card (SPEC 5.3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub describe: Option<String>,
    /// Its params hold secrets (a password, a code): the runner keeps its id and result but
    /// never its params, and never forwards it again after a restart (SPEC 5.3, 7.2).
    #[serde(default)]
    pub secret: bool,
}

pub const DEFAULT_ACTION_TIMEOUT: u32 = 30;

fn default_action_timeout() -> u32 {
    DEFAULT_ACTION_TIMEOUT
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Effect {
    Read,
    Change,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Clash {
    Apply,
    SkipIfGone,
    RefuseIfChanged,
}

impl Clash {
    fn default_for_declaration() -> Self {
        Clash::Apply
    }
}

/// `screen.open`, runner to app, answered with a [`ScreenDocument`]; also the body of the
/// event `screen.close`. `screen` is the whole id ("mail/thread/42"); its first part is the
/// app's process name without `app-`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ScreenRef {
    pub screen: String,
}

/// The event `screen.update`, app to runner, after a write changed an open screen.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ScreenUpdate {
    pub screen: String,
    pub document: ScreenDocument,
}

/// `action`, runner to app: one action a client sent, with the id it made.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ActionRequest {
    pub id: String,
    pub action: String,
    #[serde(default)]
    pub params: BTreeMap<String, Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<u64>,
}

/// The app's answer to `action`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ActionOutcome {
    pub status: ActionStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// One line of a confirm card's layout, as an action's `describe` gives it (SPEC 5.3): the
/// runner reads the value at `param`, a JSON pointer into the stored params, and shows it
/// under `label` drawn as `format`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct DescribeField {
    pub param: String,
    pub label: String,
    pub format: DescribeFormat,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DescribeFormat {
    Text,
    /// Each full address, never a display name alone.
    People,
    Date,
    Files,
    /// Every element beneath the pointer.
    List,
}
