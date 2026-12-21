//! Keeping the inbox in step with the connector (SPEC 6, 8.1): sync with the stored
//! cursor, fetch each new message, then store the changes and the next cursor at once.

use std::collections::HashMap;
use std::time::Duration;

use aio_app::{Context, Error};
use aio_protocol::mail::{self, MailChanged, MailMessage, MessageRequest, SyncChanges, SyncRequest};
use serde_json::Value;

use crate::Mail;
use crate::store::{self, Body, INBOX};

pub async fn sync_inbox(context: Context, mail: &Mail) -> Result<(), Error> {
    sync_folder(&context, mail, INBOX).await
}

/// The Sent folder brings the server's copy of each mail sent, which joins its thread. A
/// failure only delays that, so it is logged and the caller goes on.
pub async fn sync_sent(context: &Context, mail: &Mail) {
    if let Err(error) = sync_folder(context, mail, &mail.config.sent_folder).await {
        eprintln!("app-mail: syncing the Sent folder failed: {error}");
    }
}

/// The inbox, then the Sent folder: the periodic sync.
pub async fn sync_all(context: Context, mail: &Mail) -> Result<(), Error> {
    sync_inbox(context.clone(), mail).await?;
    sync_sent(&context, mail).await;
    Ok(())
}

async fn sync_folder(context: &Context, mail: &Mail, folder: &str) -> Result<(), Error> {
    let _one_at_a_time = mail.exclusive.lock().await;
    let cursor = context.read({
        let folder = folder.to_string();
        move |connection| store::cursor(connection, &folder)
    })
    .await?;
    let request = SyncRequest { account: mail.config.account.clone(), folder: folder.into(), cursor };
    let changes: SyncChanges = context.call(&mail.config.connector, mail::SYNC, &request).await?;
    let bodies = fetch_new_bodies(context, mail, folder, &changes).await?;
    let folder = folder.to_string();
    context.write(move |transaction| store::apply_sync(transaction, &folder, &changes, &bodies)).await
}

const FIRST_RETRY: Duration = Duration::from_secs(1);
const LONGEST_RETRY: Duration = Duration::from_secs(60);

/// The first sync, retried while the connector cannot answer: it may start after the app.
pub async fn sync_at_start(context: Context, mail: &Mail) -> Result<(), Error> {
    let mut delay = FIRST_RETRY;
    loop {
        match sync_inbox(context.clone(), mail).await {
            Err(Error::Remote(error)) => {
                eprintln!("app-mail: the first sync failed ({:?}); trying again in {}s", error.code, delay.as_secs());
                tokio::time::sleep(delay).await;
                delay = (delay * 2).min(LONGEST_RETRY);
            }
            done => return done,
        }
    }
}

/// Syncs when the event is about this app's account and its inbox.
pub async fn sync_on_change(context: Context, mail: &Mail, event: Value) -> Result<(), Error> {
    let changed: MailChanged = serde_json::from_value(event)
        .map_err(|_| Error::Invalid("the mail.changed body does not have the expected shape".into()))?;
    if changed.account != mail.config.account || changed.folder != INBOX {
        return Ok(());
    }
    sync_inbox(context, mail).await
}

async fn fetch_new_bodies(
    context: &Context,
    mail: &Mail,
    folder: &str,
    changes: &SyncChanges,
) -> Result<HashMap<String, Body>, Error> {
    let present = if changes.reset {
        Default::default()
    } else {
        let folder = folder.to_string();
        context.read(move |connection| store::present_ids(connection, &folder)).await?
    };
    let mut bodies = HashMap::new();
    for header in changes.changed.iter().filter(|header| !present.contains(&header.id)) {
        let request = MessageRequest { account: mail.config.account.clone(), id: header.id.clone() };
        let message: MailMessage = context.call(&mail.config.connector, mail::MESSAGE, &request).await?;
        bodies.insert(header.id.clone(), Body { text: message.text, html: message.html });
    }
    Ok(bodies)
}
