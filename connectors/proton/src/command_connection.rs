//! The IMAP connection requests run on, opened on first use and opened again after it broke.
//!
//! ponytail: one connection, so requests run one at a time; a small pool if the app's
//! requests start to queue behind a long sync.

use std::time::Duration;

use tokio::sync::Mutex;

use crate::error::Error;
use crate::imap::{self, Extensions, ImapLogin, Session};

/// Longer than a FETCH of a large folder's headers takes, shorter than the runner's 30 s.
const COMMAND_TIMEOUT: Duration = Duration::from_secs(25);

pub struct CommandConnection {
    login: ImapLogin,
    allowed: Extensions,
    open: Mutex<Option<OpenSession>>,
}

pub struct OpenSession {
    pub session: Session,
    pub extensions: Extensions,
}

impl CommandConnection {
    pub fn new(login: ImapLogin, allowed: Extensions) -> Self {
        CommandConnection { login, allowed, open: Mutex::new(None) }
    }

    /// Runs `work` on the session, opening it first if needed. A session that broke or timed
    /// out is dropped, so the next call opens a new one.
    pub async fn run<T>(&self, work: impl AsyncFnOnce(&mut OpenSession) -> Result<T, Error>) -> Result<T, Error> {
        let mut slot = self.open.lock().await;
        let outcome = tokio::time::timeout(COMMAND_TIMEOUT, async {
            if slot.is_none() {
                *slot = Some(self.open_session().await?);
            }
            let open = slot.as_mut().expect("the session was just opened");
            work(open).await
        })
        .await
        .unwrap_or(Err(Error::Timeout));
        if let Err(error) = &outcome
            && error.breaks_connection()
        {
            *slot = None;
        }
        outcome
    }

    async fn open_session(&self) -> Result<OpenSession, Error> {
        let mut session = imap::connect(&self.login).await?;
        let extensions = imap::enable_extensions(&mut session, self.allowed).await?;
        Ok(OpenSession { session, extensions })
    }
}
