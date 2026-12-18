//! One line of newline-delimited JSON on a process's Unix socket (SPEC 5.1).

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The protocol major. The runner refuses a process that registers with another one.
pub const PROTOCOL_VERSION: u32 = 1;

/// The name processes use to address the runner itself.
pub const RUNNER: &str = "runner";

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Envelope {
    pub v: u32,
    /// UUIDv7, made by the sender.
    pub id: String,
    pub kind: EnvelopeKind,
    /// Set by the runner from the socket the line arrived on; a process's own value is
    /// overwritten.
    #[serde(default)]
    pub from: String,
    /// A process name or `runner`. An event a connector sends with `to` empty goes to every
    /// app it serves.
    #[serde(default)]
    pub to: String,
    #[serde(rename = "type")]
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<EnvelopeError>,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EnvelopeKind {
    Request,
    Response,
    Event,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct EnvelopeError {
    pub code: ErrorCode,
    pub message: String,
    #[serde(default)]
    pub retry: bool,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    NotFound,
    Refused,
    Invalid,
    Unavailable,
    Timeout,
    NeedsChris,
    Internal,
}

impl Envelope {
    pub fn request(id: String, to: &str, message: &str, body: Value) -> Self {
        Self::new(id, EnvelopeKind::Request, to, message, Some(body))
    }

    pub fn event(id: String, to: &str, message: &str, body: Value) -> Self {
        Self::new(id, EnvelopeKind::Event, to, message, Some(body))
    }

    /// The answer to `request`, addressed back to its sender.
    pub fn response(id: String, request: &Envelope, outcome: Result<Value, EnvelopeError>) -> Self {
        let (body, error) = match outcome {
            Ok(body) => (Some(body), None),
            Err(error) => (None, Some(error)),
        };
        Self {
            reply_to: Some(request.id.clone()),
            body,
            error,
            ..Self::new(id, EnvelopeKind::Response, &request.from, &request.message, None)
        }
    }

    fn new(id: String, kind: EnvelopeKind, to: &str, message: &str, body: Option<Value>) -> Self {
        Self {
            v: PROTOCOL_VERSION,
            id,
            kind,
            from: String::new(),
            to: to.into(),
            message: message.into(),
            reply_to: None,
            body,
            error: None,
        }
    }
}

impl EnvelopeError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self { code, message: message.into(), retry: false }
    }
}
