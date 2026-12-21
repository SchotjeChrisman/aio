//! `mail.send {MailDraft}`: the connector sends the draft once per action id; once the
//! server has taken it, the app keeps it as the user's own mail in its thread until the copy
//! in the Sent folder syncs.

use aio_app::{Context, Error};
use aio_protocol::envelope::ErrorCode;
use aio_protocol::link::ActionStatus;
use aio_protocol::mail::{self, ChangeResult, DraftAddress, MailDraft, SendRequest};
use aio_protocol::process::{
    ActionDeclaration, ActionOutcome, ActionRequest, Clash, DescribeField, DescribeFormat, Effect,
};
use serde::Deserialize;
use serde_json::Value;

use crate::store;
use crate::sync;
use crate::{Mail, draft};

pub const SEND: &str = "mail.send";
/// The read action that lays out `mail.send`'s confirm card (SPEC 5.3).
pub const DESCRIBE_SEND: &str = "mail.describe_send";
/// SMTP through Bridge can take a while; the connector answers within this.
const SEND_TIMEOUT: u32 = 60;
/// The param with what the user typed in each Recipients field without picking it. It is the
/// compose screen's, not the draft's, so an agent's draft never carries it.
pub const TYPED: &str = "typing";

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct Typed {
    #[serde(default)]
    to: String,
    #[serde(default)]
    cc: String,
    #[serde(default)]
    bcc: String,
}

pub fn declaration() -> ActionDeclaration {
    ActionDeclaration {
        name: SEND.into(),
        effect: Effect::Change,
        queueable: true,
        clash: Clash::Apply,
        timeout: SEND_TIMEOUT,
        params: MailDraft::schema(),
        describe: Some(DESCRIBE_SEND.into()),
        secret: false,
    }
}

/// The confirm card of a mail the agent prepared: every field of the draft, the people as
/// full addresses.
pub fn describe_send() -> Vec<DescribeField> {
    [
        ("/to", "To", DescribeFormat::People),
        ("/cc", "Cc", DescribeFormat::People),
        ("/bcc", "Bcc", DescribeFormat::People),
        ("/subject", "Subject", DescribeFormat::Text),
        ("/text", "Text", DescribeFormat::Text),
        ("/in_reply_to", "In reply to", DescribeFormat::Text),
        ("/references", "References", DescribeFormat::List),
    ]
    .into_iter()
    .map(|(param, label, format)| DescribeField {
        param: param.into(),
        label: label.into(),
        format,
    })
    .collect()
}

pub async fn send(
    context: Context,
    mail: &Mail,
    action: ActionRequest,
) -> Result<ActionOutcome, Error> {
    let mut params = action.params;
    let typed = params
        .remove(TYPED)
        .map(serde_json::from_value::<Typed>)
        .transpose();
    let draft = serde_json::from_value::<MailDraft>(Value::Object(params.into_iter().collect()));
    let (Ok(mut draft), Ok(typed)) = (draft, typed) else {
        return Ok(outcome(
            ActionStatus::Refused,
            Some("mail.send takes a mail draft".into()),
        ));
    };
    if let Err(reason) = add_typed(&mut draft, typed.unwrap_or_default()) {
        return Ok(outcome(ActionStatus::Refused, Some(reason)));
    }
    if draft.to.is_empty() && draft.cc.is_empty() && draft.bcc.is_empty() {
        return Ok(outcome(
            ActionStatus::Refused,
            Some("Add someone to send it to.".into()),
        ));
    }
    let message_id = message_id(&action.id, mail.own_address());
    let request = SendRequest {
        account: mail.config.account.clone(),
        action: action.id.clone(),
        message_id: message_id.clone(),
        draft: draft.clone(),
    };
    let result = match context
        .call::<_, ChangeResult>(&mail.config.connector, mail::SEND, &request)
        .await
    {
        Ok(result) => result,
        // The connector checked the draft and sent nothing.
        Err(Error::Remote(error)) if error.code == ErrorCode::Invalid => {
            return Ok(outcome(ActionStatus::Refused, Some(error.message)));
        }
        Err(Error::Remote(error)) => return Ok(outcome(ActionStatus::Failed, Some(error.message))),
        Err(error) => return Ok(outcome(ActionStatus::Failed, Some(error.to_string()))),
    };
    if result.status == ActionStatus::Done {
        let now = (mail.clock.now)();
        let root = draft::answered_root(&draft);
        context
            .write(move |transaction| {
                let thread = match root {
                    Some(root) => store::thread_with_root(transaction, &root)?,
                    None => None,
                };
                store::record_sent(transaction, &action.id, thread, &message_id, &draft, now)
            })
            .await?;
        sync::sync_sent(&context, mail).await;
    }
    Ok(outcome(result.status, result.reason))
}

/// A typed address counts as picked, so Send never leaves it out unseen; any other text left
/// typed stops the send.
fn add_typed(draft: &mut MailDraft, typed: Typed) -> Result<(), String> {
    let fields = [
        (typed.to, &mut draft.to, "To"),
        (typed.cc, &mut draft.cc, "Cc"),
        (typed.bcc, &mut draft.bcc, "Bcc"),
    ];
    for (text, recipients, label) in fields {
        let address = text.trim();
        if address.is_empty() {
            continue;
        }
        if !is_mail_address(address) {
            return Err(format!("Pick or finish the address in {label}."));
        }
        if !recipients
            .iter()
            .any(|chosen| chosen.address.eq_ignore_ascii_case(address))
        {
            recipients.push(DraftAddress {
                name: None,
                address: address.to_owned(),
            });
        }
    }
    Ok(())
}

/// The client's test of a typed address (recipient_suggestions.dart): name@domain.tld, no
/// spaces.
fn is_mail_address(text: &str) -> bool {
    let Some((local, domain)) = text.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.contains('@')
        && (1..domain.len().saturating_sub(1)).any(|index| domain.as_bytes()[index] == b'.')
        && !text.contains(char::is_whitespace)
}

/// The Message-ID of the mail an action sends: the action id at the user's own domain, so it
/// is the same on every try of that action.
fn message_id(action: &str, own_address: &str) -> String {
    let domain = own_address
        .rsplit_once('@')
        .map_or("aio.invalid", |(_, domain)| domain);
    format!("{action}@{domain}")
}

fn outcome(status: ActionStatus, reason: Option<String>) -> ActionOutcome {
    ActionOutcome { status, reason }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// Every leaf of `value` under `pointer` that no layout line covers: a line covers its own
    /// pointer, and `people` and `list` lines everything beneath them.
    fn uncovered(
        value: &Value,
        pointer: &str,
        layout: &[DescribeField],
        missing: &mut Vec<String>,
    ) {
        let covering = layout.iter().find(|line| line.param == pointer);
        if covering.is_some_and(|line| {
            matches!(line.format, DescribeFormat::People | DescribeFormat::List)
                || !is_branch(value)
        }) {
            return;
        }
        match value {
            Value::Object(fields) if !fields.is_empty() => {
                for (name, field) in fields {
                    uncovered(field, &format!("{pointer}/{name}"), layout, missing);
                }
            }
            Value::Array(items) if !items.is_empty() => {
                for (index, item) in items.iter().enumerate() {
                    uncovered(item, &format!("{pointer}/{index}"), layout, missing);
                }
            }
            _ => missing.push(pointer.to_string()),
        }
    }

    fn is_branch(value: &Value) -> bool {
        matches!(value, Value::Object(fields) if !fields.is_empty())
            || matches!(value, Value::Array(items) if !items.is_empty())
    }

    #[test]
    fn the_confirm_card_covers_every_leaf_of_a_draft_and_never_the_root() {
        let layout = describe_send();
        assert!(
            layout
                .iter()
                .all(|line| !line.param.is_empty() && line.param != "/")
        );
        let full = json!({
            "to": [{"name": "Ada", "address": "ada@example.org"}],
            "cc": [{"name": null, "address": "jo@example.org"}],
            "bcc": [],
            "subject": "Re: Plans",
            "text": "See you",
            "in_reply_to": null,
            "references": ["a@x", "b@x"],
        });
        let draft: MailDraft =
            serde_json::from_value(full.clone()).expect("the example is a draft");
        assert_eq!(
            serde_json::to_value(&draft).unwrap(),
            full,
            "the example names every field"
        );
        let mut missing = Vec::new();
        uncovered(&full, "", &layout, &mut missing);
        assert!(missing.is_empty(), "uncovered: {missing:?}");
    }

    #[test]
    fn a_mail_address_is_name_at_a_dotted_domain_without_spaces() {
        for address in [
            "orla@example.org",
            "a.b+c@mail.example.org",
            "x@a..b",
            "x@..a",
        ] {
            assert!(is_mail_address(address), "{address}");
        }
        for text in [
            "orla",
            "orla@",
            "@example.org",
            "orla@example",
            "orla@.org",
            "orla@example.",
            "a@b@example.org",
            "or la@example.org",
        ] {
            assert!(!is_mail_address(text), "{text}");
        }
    }

    #[test]
    fn a_typed_address_joins_its_own_field_once() {
        let orla = DraftAddress {
            name: Some("Orla".into()),
            address: "orla@example.org".into(),
        };
        let mut draft: MailDraft =
            serde_json::from_value(json!({"to": [orla], "subject": "", "text": ""})).unwrap();
        let typed = Typed {
            to: "ORLA@example.org".into(),
            cc: String::new(),
            bcc: "tom@example.org".into(),
        };
        add_typed(&mut draft, typed).unwrap();
        assert_eq!(draft.to.len(), 1);
        assert!(draft.cc.is_empty());
        assert_eq!(draft.bcc[0].address, "tom@example.org");
    }

    #[test]
    fn a_message_id_is_the_action_at_the_users_domain() {
        assert_eq!(message_id("0193", "me@example.org"), "0193@example.org");
        assert_eq!(message_id("0193", "fixture"), "0193@aio.invalid");
    }
}
