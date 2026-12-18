use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::screen::Bound;

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeTone {
    Info,
    Offline,
    Warning,
    Error,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NoticeProps {
    pub tone: NoticeTone,
    pub title: Bound<String>,
    pub text: Bound<String>,
}

/// Failed, it sends `retry`.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct OutboxStatusProps {
    pub text: Bound<String>,
    #[serde(default)]
    pub failed: Bound<bool>,
}

/// `action` labels a text action ("Undo"), which sends `press`.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ToastProps {
    pub text: Bound<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<Bound<String>>,
}

/// A spinner with a label, or with `fraction` (0 to 1) a bar under the label and its
/// `detail` ("150 of 240 KB").
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ProgressProps {
    pub label: Bound<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fraction: Option<Bound<f64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<Bound<String>>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MenuItem {
    pub label: String,
    pub icon: String,
    #[serde(default)]
    pub destructive: bool,
}

/// Picking an item writes its label to `value` and sends `change`.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MenuProps {
    pub items: Bound<Vec<MenuItem>>,
    pub value: Bound<String>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TooltipProps {
    pub text: Bound<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shortcut: Option<String>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogForm {
    Sheet,
    Centred,
}

/// Its buttons are its children.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DialogProps {
    pub form: DialogForm,
    pub title: Bound<String>,
    pub text: Bound<String>,
}
