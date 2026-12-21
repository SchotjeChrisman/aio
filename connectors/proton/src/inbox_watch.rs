//! IDLE on INBOX on a connection of its own: each change becomes one call of `changed`, and a
//! dropped connection is opened again with backoff.

use std::time::Duration;

use async_imap::extensions::idle::IdleResponse;

use crate::error::{Error, log};
use crate::imap::{self, ImapLogin};

type IdleHandle = async_imap::extensions::idle::Handle<Box<dyn imap::ImapStream>>;

pub const INBOX: &str = "INBOX";

const FIRST_RETRY: Duration = Duration::from_secs(1);
const LAST_RETRY: Duration = Duration::from_secs(60);
/// Servers may end an IDLE after 30 minutes (RFC 2177), so it is renewed before.
const IDLE_RENEWAL: Duration = Duration::from_secs(25 * 60);
/// A new mail comes as EXISTS, RECENT and FETCH in a burst; they become one call.
const BURST_WINDOW: Duration = Duration::from_millis(300);

/// Runs for as long as the connector does. `changed` is also called each time IDLE starts,
/// because anything may have changed while nobody was watching.
pub async fn watch_inbox(login: ImapLogin, changed: impl Fn()) {
    let mut retry = FIRST_RETRY;
    loop {
        let error = idle_until_dropped(&login, &changed, &mut retry).await;
        log(&format!("watching {INBOX} stopped, retrying in {} s: {error}", retry.as_secs()));
        tokio::time::sleep(retry).await;
        retry = (retry * 2).min(LAST_RETRY);
    }
}

async fn idle_until_dropped(login: &ImapLogin, changed: &impl Fn(), retry: &mut Duration) -> Error {
    match watch_session(login, changed, retry).await {
        Ok(never) => match never {},
        Err(error) => error,
    }
}

async fn watch_session(login: &ImapLogin, changed: &impl Fn(), retry: &mut Duration) -> Result<std::convert::Infallible, Error> {
    let mut session = imap::connect(login).await?;
    session.examine(INBOX).await?;
    let mut first = true;
    loop {
        let mut idle = session.idle();
        idle.init().await?;
        if first {
            *retry = FIRST_RETRY;
            changed();
            first = false;
        }
        let saw_change = wait_for_change(&mut idle).await?;
        session = idle.done().await?;
        if saw_change {
            changed();
        }
    }
}

/// Waits until the server reports something or the IDLE is due for renewal; true for a report.
async fn wait_for_change(idle: &mut IdleHandle) -> Result<bool, Error> {
    if !wait_once(idle, IDLE_RENEWAL).await? {
        return Ok(false);
    }
    while wait_once(idle, BURST_WINDOW).await? {}
    Ok(true)
}

async fn wait_once(idle: &mut IdleHandle, limit: Duration) -> Result<bool, Error> {
    // The stop source ends the wait when dropped, so it lives until the wait is over.
    let (wait, _stop) = idle.wait_with_timeout(limit);
    match wait.await? {
        IdleResponse::NewData(_) => Ok(true),
        IdleResponse::Timeout => Ok(false),
        // Never interrupted here: the stream ended, so the connection closed.
        IdleResponse::ManualInterrupt => Err(async_imap::error::Error::ConnectionLost.into()),
    }
}
