//! The mail connector contract (SPEC 8.1) served for one account.

use std::path::Path;
use std::time::Duration;

use aio_protocol::envelope::{Envelope, EnvelopeError, ErrorCode};
use aio_protocol::link::ActionStatus;
use aio_protocol::mail::{
    self, ChangeResult, FlagRequest, Folders, FoldersRequest, MailMessage, MessageRequest, SendRequest, SyncChanges,
    SyncRequest,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::action_log::{ActionLog, Start};
use crate::command_connection::{CommandConnection, OpenSession};
use crate::error::Error;
use crate::fault;
use crate::imap::{self, Extensions, ImapLogin};
use crate::message_id::MessageId;
use crate::parse::{Listing, message_from_raw};
use crate::smtp::{self, Delivery, SmtpLogin};
use crate::snapshots::SnapshotStore;
use crate::sync;

const ACTIONS_FILE: &str = "actions.sqlite";
const SYNC_FILE: &str = "sync.sqlite";
const MESSAGE_ITEMS: &str = "(UID FLAGS INTERNALDATE BODY.PEEK[])";
/// How long connecting and sending may each take, so the answer comes within `mail.send`'s
/// declared 60 seconds.
const SMTP_WAIT: Duration = Duration::from_secs(25);

pub struct MailService {
    account: String,
    connection: CommandConnection,
    actions: ActionLog,
    snapshots: SnapshotStore,
    sending: Option<Sending>,
}

/// Where mail goes out, and the address it goes out from.
pub struct Sending {
    pub login: SmtpLogin,
    pub from: String,
}

impl MailService {
    /// `allowed` is every extension in production; tests narrow it to run the fallbacks.
    pub fn open(account: String, login: ImapLogin, allowed: Extensions, data_dir: &Path) -> Result<Self, Error> {
        Ok(MailService {
            account,
            connection: CommandConnection::new(login, allowed),
            actions: ActionLog::open(&data_dir.join(ACTIONS_FILE))?,
            snapshots: SnapshotStore::open(&data_dir.join(SYNC_FILE))?,
            sending: None,
        })
    }

    pub fn with_sending(mut self, sending: Sending) -> Self {
        self.sending = Some(sending);
        self
    }

    /// Answers one request from an app.
    pub async fn handle(&self, request: &Envelope) -> Result<Value, EnvelopeError> {
        let outcome = match request.message.as_str() {
            mail::FOLDERS => answer(self.folders(body(request)?).await),
            mail::SYNC => answer(self.sync(body(request)?).await),
            mail::MESSAGE => answer(self.message(body(request)?).await),
            mail::FLAG => answer(self.flag(body(request)?).await),
            mail::SEND => answer(self.send(body(request)?).await),
            other => return Err(EnvelopeError::new(ErrorCode::NotFound, format!("unknown request {other}"))),
        };
        outcome.map_err(|error| error.to_envelope_error())
    }

    pub async fn folders(&self, request: FoldersRequest) -> Result<Folders, Error> {
        self.check_account(&request.account)?;
        let folders = self.connection.run(async |open: &mut OpenSession| imap::list_folders(&mut open.session).await).await?;
        Ok(Folders { folders })
    }

    pub async fn sync(&self, request: SyncRequest) -> Result<SyncChanges, Error> {
        self.check_account(&request.account)?;
        let cursor = request.cursor.as_deref();
        self.connection.run(async |open: &mut OpenSession| sync::sync(open, &self.snapshots, &request.folder, cursor).await).await
    }

    pub async fn message(&self, request: MessageRequest) -> Result<MailMessage, Error> {
        self.check_account(&request.account)?;
        let id = MessageId::decode(&request.id)?;
        self.connection
            .run(async |open: &mut OpenSession| {
                select_message_folder(open, &id).await?;
                let fetched = imap::uid_fetch(&mut open.session, &id.uid.to_string(), MESSAGE_ITEMS, None).await?;
                let message = fetched.messages.into_iter().find(|message| message.uid == id.uid);
                let (message, raw) = message
                    .and_then(|message| message.content.clone().map(|raw| (message, raw)))
                    .ok_or_else(|| Error::NotFound(format!("message {}", request.id)))?;
                let listing = Listing {
                    id: request.id.clone(),
                    folder: &id.folder,
                    seen: message.seen,
                    internal_date: message.internal_date.as_deref(),
                };
                Ok(message_from_raw(listing, &raw))
            })
            .await
    }

    /// Marks a message read or unread once per action id (SPEC 7.2).
    pub async fn flag(&self, request: FlagRequest) -> Result<ChangeResult, Error> {
        self.check_account(&request.account)?;
        if let Some(earlier) = self.actions.earlier(&request.action)? {
            return Ok(result_of(earlier));
        }
        let id = MessageId::decode(&request.id)?;
        let outcome = self
            .connection
            .run(async |open: &mut OpenSession| {
                // Selected before `started` is written, so a server that is down leaves no record.
                select_message_folder(open, &id).await?;
                match self.actions.start(&request.action)? {
                    Start::Begun => {}
                    earlier => return Ok(result_of(earlier)),
                }
                let status = match imap::store_seen(&mut open.session, id.uid, request.seen).await {
                    Ok(()) => ActionStatus::Done,
                    Err(error) if !error.breaks_connection() => ActionStatus::Failed,
                    Err(error) => return Err(error),
                };
                fault::exit_if_after_send();
                let result = ChangeResult::of(status);
                self.actions.finish(&request.action, &result)?;
                Ok(result)
            })
            .await;
        match outcome {
            Ok(result) => Ok(result),
            // The STORE may or may not have reached the server.
            Err(error) if self.actions.earlier(&request.action)? == Some(Start::AlreadyStarted) => {
                crate::error::log(&format!("mail.flag ended unsure: {error}"));
                Ok(ChangeResult::of(ActionStatus::Unknown))
            }
            Err(error) => Err(error),
        }
    }

    /// Sends a draft once per action id (SPEC 7.2). `started` is written once the server has
    /// taken the login, so a server that is down leaves no record and the same id may try
    /// again; from then on a failure leaves `started`, and the id is answered `unknown`.
    pub async fn send(&self, request: SendRequest) -> Result<ChangeResult, Error> {
        self.check_account(&request.account)?;
        let sending = self.sending.as_ref().ok_or_else(|| Error::Invalid("this account cannot send mail".into()))?;
        if let Some(earlier) = self.actions.earlier(&request.action)? {
            return Ok(result_of(earlier));
        }
        let outgoing = smtp::compose(&request.draft, &sending.from, &request.message_id)?;
        let session = tokio::time::timeout(SMTP_WAIT, smtp::connect(&sending.login)).await.map_err(|_| Error::Timeout)??;
        match self.actions.start(&request.action)? {
            Start::Begun => {}
            earlier => return Ok(result_of(earlier)),
        }
        let result = match tokio::time::timeout(SMTP_WAIT, session.send(&outgoing)).await {
            Ok(Ok(Delivery::Accepted)) => ChangeResult::of(ActionStatus::Done),
            Ok(Ok(Delivery::Rejected(reason))) => ChangeResult::failed(reason),
            Ok(Err(error)) => return Ok(unsure("mail.send", &error)),
            Err(_) => return Ok(unsure("mail.send", &Error::Timeout)),
        };
        fault::exit_if_after_send();
        // The server has answered: a lost record must not turn a sent mail into a failure the
        // user would send again. `started` stays, so a repeat is answered unknown too.
        if let Err(error) = self.actions.finish(&request.action, &result) {
            return Ok(unsure("mail.send", &error));
        }
        Ok(result)
    }

    fn check_account(&self, account: &str) -> Result<(), Error> {
        if account == self.account {
            return Ok(());
        }
        Err(Error::NotFound(format!("account {account}")))
    }
}

/// Selects the folder of `id`; a rebuilt folder no longer holds the message the id named.
async fn select_message_folder(open: &mut OpenSession, id: &MessageId) -> Result<(), Error> {
    let state = imap::select(&mut open.session, &id.folder, open.extensions).await?;
    if state.validity != id.validity {
        return Err(Error::NotFound(format!("message {}", id.encode())));
    }
    Ok(())
}

/// A change that may or may not have reached the server keeps its `started` record.
fn unsure(what: &str, error: &Error) -> ChangeResult {
    crate::error::log(&format!("{what} ended unsure: {error}"));
    ChangeResult::of(ActionStatus::Unknown)
}

fn result_of(earlier: Start) -> ChangeResult {
    match earlier {
        Start::AlreadyDone(result) => result,
        Start::AlreadyStarted | Start::Begun => ChangeResult::of(ActionStatus::Unknown),
    }
}

fn body<T: DeserializeOwned>(request: &Envelope) -> Result<T, EnvelopeError> {
    let body = request.body.clone().unwrap_or_default();
    serde_json::from_value(body)
        .map_err(|error| EnvelopeError::new(ErrorCode::Invalid, format!("the body of {}: {error}", request.message)))
}

fn answer<T: Serialize>(outcome: Result<T, Error>) -> Result<Value, Error> {
    outcome.map(|value| serde_json::to_value(value).expect("an answer serialises"))
}
