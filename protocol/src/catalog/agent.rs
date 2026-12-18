//! The agent's conversation. Lines that state what the runner guarantees ("Prepared by
//! AIO, runs only when you confirm", "Shown by the agent") are the client's own text, so
//! no screen can change them.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{LabelledValue, Person};
use crate::screen::Bound;

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PromptProps {
    pub text: Bound<String>,
}

/// Plain text, never markdown; its link chips are its children.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AnswerProps {
    pub text: Bound<String>,
}

/// An answer citing its sources as `[n]`; `streaming` shows the caret while it grows.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AnswerCitedProps {
    pub text: Bound<String>,
    #[serde(default)]
    pub streaming: Bound<bool>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AgentStepProps {
    pub text: Bound<String>,
    #[serde(default)]
    pub done: Bound<bool>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfirmState {
    Waiting,
    Done,
    Cancelled,
}

/// A change the agent prepared, drawn by the runner from the stored params. Waiting, it
/// sends `cancel` or `confirm`; done, it shows `result` ("Sent at 10:21").
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ConfirmCardProps {
    pub title: Bound<String>,
    pub fields: Bound<Vec<LabelledValue>>,
    pub confirm_label: Bound<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confirm_icon: Option<String>,
    #[serde(default)]
    pub destructive: bool,
    pub state: Bound<ConfirmState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<Bound<String>>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentForm {
    Phone,
    Desktop,
}

/// Title and the new-conversation button, which sends `restart`; on the phone also a close
/// button, which sends `close`.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AgentHeaderProps {
    pub form: AgentForm,
    pub title: Bound<String>,
}

/// What the agent was asked about; its cross sends `remove`.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ContextChipProps {
    pub app: String,
    pub label: Bound<String>,
}

/// Picking one writes it to `value` and sends `change`.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SuggestionsProps {
    pub intro: Bound<String>,
    pub items: Bound<Vec<String>>,
    pub value: Bound<String>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ThinkingProps {}

/// The agent's steps folded under one summary line; the steps are its children.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct StepsProps {
    pub summary: Bound<String>,
}

/// `screen` is AIO's own screen the source opens.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Source {
    pub app: String,
    pub title: String,
    pub screen: String,
}

/// Numbered as the answer cites them, folded under `label` ("3 sources").
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SourcesProps {
    pub label: Bound<String>,
    pub sources: Bound<Vec<Source>>,
}

/// Picking a person writes the name to `value` and sends `change`.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChoiceReplyProps {
    pub question: Bound<String>,
    pub choices: Bound<Vec<Person>>,
    pub value: Bound<String>,
}

/// A screen the agent drew, framed as the agent's; its content is its children and
/// `open_label` ("Open in Calendar") sends `open`.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AgentScreenProps {
    pub title: Bound<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open_label: Option<Bound<String>>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentErrorKind {
    Offline,
    Provider,
    Refused,
}

/// `retry_label` ("Try again") sends `retry`.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AgentErrorProps {
    pub kind: AgentErrorKind,
    pub text: Bound<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retry_label: Option<Bound<String>>,
}

/// Copy and ask again, sending `copy` and `retry`.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AnswerActionsProps {}

/// The agent over a phone screen; the conversation is its children.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AgentSheetProps {}

/// The agent beside a desktop screen; the conversation is its children.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AgentPanelProps {}
