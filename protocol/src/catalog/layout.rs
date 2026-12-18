use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::screen::Bound;

/// The page every screen's root is; its children stack from the top.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ScreenProps {}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ColumnProps {
    /// Space between children, a step of the spacing scale; none when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gap: Option<u8>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RowProps {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gap: Option<u8>,
}

/// Repeats the element named `template` once per item; inside it, `$item` points into
/// that item.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ListProps {
    pub items: Bound<Vec<serde_json::Value>>,
    pub template: String,
}

/// Places another screen inside this one; the client opens it as its own screen.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EmbedProps {
    pub screen: String,
}

/// Plain text. `size` is a screen's own title line (a thread's subject),
/// body text, or a note beside it ("4 mails").
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TextProps {
    pub text: Bound<String>,
    #[serde(default)]
    pub muted: bool,
    #[serde(default)]
    pub size: TextSize,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextSize {
    Title,
    #[default]
    Body,
    Note,
}
