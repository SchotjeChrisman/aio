//! Shorthands for writing a screen document.

use std::collections::BTreeMap;

use aio_protocol::catalog::{CATALOG_VERSION, Component};
use aio_protocol::screen::{ActionCall, Bound, Element, ScreenDocument};
use serde_json::Value;

/// A document for the screen being drawn; `aio-app` fills in its id, and the runner its
/// version.
pub fn document(root: &str, state: Value, elements: BTreeMap<String, Element>) -> ScreenDocument {
    ScreenDocument {
        screen: String::new(),
        version: 0,
        catalog: CATALOG_VERSION,
        root: root.to_string(),
        state,
        elements,
    }
}

pub fn element(component: Component) -> Element {
    Element { component, children: Vec::new(), on: BTreeMap::new(), visible: None }
}

pub fn state<T>(pointer: &str) -> Bound<T> {
    Bound::State { state: pointer.to_string() }
}

pub fn item<T>(pointer: &str) -> Bound<T> {
    Bound::Item { item: pointer.to_string() }
}

/// An action call with no instant result.
pub fn call(action: &str, params: impl IntoIterator<Item = (&'static str, Value)>) -> ActionCall {
    ActionCall {
        action: action.to_string(),
        params: params.into_iter().map(|(name, value)| (name.to_string(), value)).collect(),
        optimistic: Vec::new(),
        queueable: false,
    }
}
