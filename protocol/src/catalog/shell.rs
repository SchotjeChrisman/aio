use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::Badge;
use crate::screen::Bound;

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeaderPlace {
    Home,
    App,
    Deep,
    Desktop,
}

/// The screen's top bar: home button (phone), the trail of places before this one, the
/// title, an optional note ("3 unread") and the Ask button on app screens of the phone.
/// It sends `home`, `open` with the index of a place in the trail, and `ask`.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HeaderProps {
    pub place: HeaderPlace,
    #[serde(default)]
    pub trail: Bound<Vec<String>>,
    pub title: Bound<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<Bound<String>>,
}

/// Places from the app down to the current one; each but the last sends `open` with
/// its index.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BreadcrumbsProps {
    pub trail: Bound<Vec<String>>,
}

/// A row of the desktop sidebar; `app` absent draws the Home row. It sends `press`.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SidebarRowProps {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app: Option<String>,
    pub label: Bound<String>,
    #[serde(default)]
    pub open: Bound<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub badge: Option<Bound<Badge>>,
}

/// It sends `press`.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DrawerRowProps {
    pub app: String,
    pub label: Bound<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub badge: Option<Bound<Badge>>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DrawerEdgeProps {}

/// `action` labels a text action at the end ("Edit"), which sends `press`.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SectionHeadingProps {
    pub text: Bound<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<Bound<String>>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GreetingProps {
    pub greeting: Bound<String>,
    pub date: Bound<String>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TabsProps {
    pub tabs: Bound<Vec<String>>,
    pub value: Bound<String>,
}
