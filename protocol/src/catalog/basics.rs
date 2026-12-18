use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::Badge;
use crate::screen::Bound;

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppIconSize {
    Small,
    Large,
}

/// An app's glyph on its tile. `app` names a glyph of the client's set; a name the set
/// lacks draws a plain tile.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AppIconProps {
    pub app: String,
    pub size: AppIconSize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub badge: Option<Bound<Badge>>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct StateDotProps {
    pub state: Bound<Badge>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq)]
pub enum AvatarSize {
    Small,
    Medium,
    Large,
}

/// A person's initials in a circle; the client takes the initials from the name.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AvatarProps {
    pub name: Bound<String>,
    pub size: AvatarSize,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DividerProps {}
