//! What every connector shares (SPEC 8.5, 8.6): linking an account, which may need the
//! user to sign in, type a code or scan a QR code.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Event, connector to app, with [`NeedsUser`]: the account needs the user before the
/// connector can serve it. The app draws the step and answers it with [`LINK`].
pub const NEEDS_USER: &str = "needs_user";
/// Request, app to connector, with [`LinkRequest`]: the user's answer to the step asked
/// for; answered with a [`LinkAnswer`].
pub const LINK: &str = "link";

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct NeedsUser {
    pub account: String,
    pub step: LinkStep,
    /// Why the step is asked again ("Wrong user name or password."), for the user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub problem: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LinkStep {
    /// Linking a device by scanning `payload` (Signal, WhatsApp).
    Qr { payload: String },
    /// A one-time code, such as a two-factor code; answered under [`CODE_FIELD`].
    Code { label: String },
    /// A sign-in form; each field is answered under its `name`.
    Login { fields: Vec<LoginField> },
    /// A step a newer connector asks for; the app shows that it cannot draw it.
    #[serde(other)]
    Unknown,
}

/// The answer key of a [`LinkStep::Code`].
pub const CODE_FIELD: &str = "code";

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct LoginField {
    pub name: String,
    pub label: String,
    /// A password: drawn hidden.
    #[serde(default)]
    pub secret: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct LinkRequest {
    pub account: String,
    /// Field name to what the user typed.
    pub answers: BTreeMap<String, String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct LinkAnswer {
    /// The next step, or none once the account is linked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<NeedsUser>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn steps_carry_their_kind_and_an_unknown_kind_still_reads() {
        let step = LinkStep::Code {
            label: "Two-factor code".into(),
        };
        assert_eq!(
            serde_json::to_value(&step).unwrap(),
            json!({"kind": "code", "label": "Two-factor code"})
        );
        let unknown: LinkStep = serde_json::from_value(json!({"kind": "passkey"})).unwrap();
        assert_eq!(unknown, LinkStep::Unknown);
    }
}
