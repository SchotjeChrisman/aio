//! Each of these sends its `press` event.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::screen::Bound;

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Destructive,
    Secondary,
    Quiet,
}

/// `icon` names a Lucide icon.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ButtonProps {
    pub kind: ButtonKind,
    pub label: Bound<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(default)]
    pub disabled: Bound<bool>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconButtonKind {
    Outlined,
    Plain,
}

/// `label` is what a screen reader says and the tooltip shows.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IconButtonProps {
    pub kind: IconButtonKind,
    pub icon: String,
    pub label: String,
    #[serde(default)]
    pub disabled: Bound<bool>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextActionTone {
    Muted,
    Accent,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TextActionProps {
    pub label: Bound<String>,
    pub tone: TextActionTone,
}

/// One of the agent's links to a normal screen.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LinkChipProps {
    pub label: Bound<String>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AskButtonProps {}
