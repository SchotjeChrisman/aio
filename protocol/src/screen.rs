//! A screen document in json-render style: a flat map of elements under one root, with
//! props that may point into the document's state.

use std::borrow::Cow;
use std::collections::BTreeMap;

use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::{Deserialize, Serialize};

use crate::catalog::Component;

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
pub struct ScreenDocument {
    pub screen: String,
    pub version: u64,
    pub catalog: u32,
    pub root: String,
    pub state: serde_json::Value,
    pub elements: BTreeMap<String, Element>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
pub struct Element {
    #[serde(flatten)]
    pub component: Component,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub on: BTreeMap<String, ActionCall>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visible: Option<Bound<bool>>,
}

/// What an event runs: a declared action and its params, which may hold `$state` and
/// `$item` pointers.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
pub struct ActionCall {
    pub action: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub params: BTreeMap<String, serde_json::Value>,
    /// RFC 6902 operations on the screen's state that the client applies at once and keeps
    /// until the result; a refused or failed result rolls them back (SPEC 7.4).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub optimistic: Vec<serde_json::Value>,
    /// Copied from the action's declaration: the client may keep the call in its outbox
    /// while the runner is out of reach (SPEC 7.3).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub queueable: bool,
}

/// A prop as an app writes it: the value itself, or a JSON pointer the client resolves.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(untagged)]
pub enum Bound<T> {
    State {
        #[serde(rename = "$state")]
        state: String,
    },
    Item {
        #[serde(rename = "$item")]
        item: String,
    },
    BindState {
        #[serde(rename = "$bindState")]
        bind_state: String,
    },
    Value(T),
}

impl<T: Default> Default for Bound<T> {
    fn default() -> Self {
        Bound::Value(T::default())
    }
}

impl<T> From<T> for Bound<T> {
    fn from(value: T) -> Self {
        Bound::Value(value)
    }
}

/// The schema describes props as the client parses them, after it has resolved every
/// pointer, so a bound prop has the schema of its value. `subschema_for` keeps a named
/// value type (an enum) under its own name, so its generated Dart type keeps it too.
impl<T: JsonSchema> JsonSchema for Bound<T> {
    fn schema_name() -> Cow<'static, str> {
        T::schema_name()
    }

    fn inline_schema() -> bool {
        true
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        generator.subschema_for::<T>()
    }
}
