//! The JSON bodies of the unlock service's HTTPS API (SPEC 2, 3), and its errors.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::devices::{Device, DeviceState};

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LockState {
    Locked,
    Unlocking,
    Unlocked,
}

/// One wrong passphrase, as failed.json and `GET /v1/state` list it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FailedAttempt {
    /// The device's name.
    pub device: String,
    /// RFC 3339 UTC.
    pub at: String,
}

#[derive(Debug, Serialize)]
pub struct StateAnswer {
    pub state: LockState,
    pub failed_attempts: Vec<FailedAttempt>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

#[derive(Deserialize)]
pub struct UnlockRequest {
    pub passphrase: String,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct UnlockAnswer {
    pub state: LockState,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

#[derive(Serialize)]
pub struct DevicesAnswer {
    pub devices: Vec<Device>,
}

#[derive(Debug, Serialize)]
pub struct PairCodeAnswer {
    pub code: String,
    /// RFC 3339 UTC.
    pub expires_at: String,
    pub server_fingerprint: String,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PairCodeState {
    Open,
    Paired,
    Expired,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct NewDeviceAnswer {
    pub name: String,
    pub fingerprint: String,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct PairCodeStatusAnswer {
    pub state: PairCodeState,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device: Option<NewDeviceAnswer>,
}

#[derive(Deserialize)]
pub struct PairRequest {
    pub code: String,
    pub name: String,
}

#[derive(Debug, Serialize)]
pub struct PairAnswer {
    pub state: DeviceState,
    /// The new device's own fingerprint, which it shows for the confirm.
    pub fingerprint: String,
}

#[derive(Debug, Serialize)]
pub struct ConfirmAnswer {
    pub state: DeviceState,
}

/// An answer other than success: an HTTP status and `{"error": message}`.
#[derive(Debug, PartialEq)]
pub struct ApiError {
    pub status: u16,
    pub message: String,
    pub retry_after: Option<Duration>,
}

impl ApiError {
    pub fn new(status: u16, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
            retry_after: None,
        }
    }

    pub fn bad_request(message: impl Into<String>) -> Self {
        Self::new(400, message)
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::new(404, message)
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        Self::new(409, message)
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::new(500, message)
    }

    pub fn retry_after(mut self, wait: Duration) -> Self {
        self.retry_after = Some(wait);
        self
    }
}

impl From<std::io::Error> for ApiError {
    fn from(error: std::io::Error) -> Self {
        Self::internal(format!("cannot write the service's files: {error}"))
    }
}
