//! A field's `value` is normally `$bindState`, so what the user types lives in the client's
//! state; fields send `change`, and those with a send or enter key also `submit`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::Person;
use crate::screen::Bound;

/// The agent's field, with the gradient ring; `busy` while the agent answers, when its
/// stop button sends `stop`.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AskFieldProps {
    pub placeholder: Bound<String>,
    pub value: Bound<String>,
    #[serde(default)]
    pub busy: Bound<bool>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SearchFieldProps {
    pub placeholder: Bound<String>,
    pub value: Bound<String>,
}

/// `help` shows under the field; `error` takes its place when present.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TextFieldProps {
    pub label: Bound<String>,
    pub value: Bound<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<Bound<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub help: Option<Bound<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<Bound<String>>,
    #[serde(default)]
    pub disabled: Bound<bool>,
    /// Hides what is typed, for a password a connector asks for (SPEC 8.6).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secret: Option<bool>,
}

/// Chosen people as chips, then what is being typed, with `suggestions` for it below.
/// Picking a suggestion adds it to `recipients` (bound with `$bindState`) and sends
/// `change`.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RecipientsFieldProps {
    pub label: Bound<String>,
    pub recipients: Bound<Vec<Person>>,
    pub value: Bound<String>,
    #[serde(default)]
    pub suggestions: Bound<Vec<Person>>,
}

/// It sends `submit`, and from its tools `replyAll`, `forward` and `attach`.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ComposerProps {
    pub placeholder: Bound<String>,
    pub value: Bound<String>,
    pub send_label: Bound<String>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CheckboxProps {
    pub label: Bound<String>,
    pub value: Bound<bool>,
}

/// One choice of a group: the group's radios bind `value` to the same state path, and
/// this one is on when that value equals `option`.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RadioProps {
    pub label: Bound<String>,
    pub option: String,
    pub value: Bound<String>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SwitchProps {
    pub label: Bound<String>,
    pub value: Bound<bool>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SelectProps {
    pub options: Bound<Vec<String>>,
    pub value: Bound<String>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SegmentedControlProps {
    pub options: Bound<Vec<String>>,
    pub value: Bound<String>,
}

/// Shows its value as a whole percentage of the range.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SliderProps {
    pub value: Bound<f64>,
    pub min: f64,
    pub max: f64,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateTimeKind {
    Date,
    Time,
}

/// `value` is an ISO 8601 date (`2026-12-18`) or time (`20:00`); the client writes it
/// out in the user's language. Pressing it sends `press`, for the screen to offer a picker.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DateTimeFieldProps {
    pub kind: DateTimeKind,
    pub value: Bound<String>,
}

/// A month's grid. `month` is `2026-12`; `value` is the chosen ISO date and `today` the
/// date edged as today. Its arrows send `previous` and `next`.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MonthProps {
    pub month: Bound<String>,
    pub value: Bound<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub today: Option<Bound<String>>,
}
