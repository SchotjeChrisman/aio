//! `mail.mark_read {thread, read}`: flags each message of the thread whose seen flag
//! differs at the connector, then stores the flags the connector applied.

use aio_app::{Context, Error};
use aio_protocol::link::ActionStatus;
use aio_protocol::mail::{self, ChangeResult, FlagRequest};
use aio_protocol::process::{ActionDeclaration, ActionOutcome, ActionRequest, Clash, Effect};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::Mail;
use crate::store;

pub const MARK_READ: &str = "mail.mark_read";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MarkRead {
    thread: i64,
    read: bool,
}

pub fn declaration() -> ActionDeclaration {
    ActionDeclaration {
        name: MARK_READ.into(),
        effect: Effect::Change,
        queueable: true,
        clash: Clash::SkipIfGone,
        timeout: aio_protocol::process::DEFAULT_ACTION_TIMEOUT,
        params: json!({
            "type": "object",
            "properties": {"thread": {"type": "integer"}, "read": {"type": "boolean"}},
            "required": ["thread", "read"],
            "additionalProperties": false
        }),
        describe: None,
        secret: false,
    }
}

pub async fn mark_read(context: Context, mail: &Mail, action: ActionRequest) -> Result<ActionOutcome, Error> {
    let params = Value::Object(action.params.into_iter().collect());
    let Ok(MarkRead { thread, read }) = serde_json::from_value(params) else {
        return Ok(outcome(ActionStatus::Refused, Some("mail.mark_read takes a thread number and read".into())));
    };
    let _one_at_a_time = mail.exclusive.lock().await;
    // A thread that is gone has nothing to flag: done (skip_if_gone).
    let to_flag = context.read(move |connection| store::messages_to_flag(connection, thread, read)).await?;

    let mut flagged = Vec::new();
    let mut result = outcome(ActionStatus::Done, None);
    for (row, remote_id) in to_flag {
        let request = FlagRequest {
            account: mail.config.account.clone(),
            action: format!("{}:{}", action.id, remote_id),
            id: remote_id,
            seen: read,
        };
        match context.call::<_, ChangeResult>(&mail.config.connector, mail::FLAG, &request).await {
            Ok(ChangeResult { status: ActionStatus::Done, .. }) => flagged.push(row),
            Ok(ChangeResult { status, .. }) => {
                result = outcome(status, Some(format!("the mail service answered {status:?} for a message")));
                break;
            }
            Err(Error::Remote(error)) => {
                result = outcome(ActionStatus::Failed, Some(error.message));
                break;
            }
            Err(error) => {
                result = outcome(ActionStatus::Failed, Some(error.to_string()));
                break;
            }
        }
    }
    if !flagged.is_empty() {
        context.write(move |transaction| store::set_seen(transaction, &flagged, read)).await?;
    }
    Ok(result)
}

fn outcome(status: ActionStatus, reason: Option<String>) -> ActionOutcome {
    ActionOutcome { status, reason }
}
