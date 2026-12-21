//! What can go wrong in the connector, and how each failure is told to the app.

use std::fmt;

use aio_protocol::envelope::{EnvelopeError, ErrorCode};

#[derive(Debug)]
pub enum Error {
    /// The IMAP server or the connection to it.
    Imap(async_imap::error::Error),
    /// An IMAP command or a Bridge sign-in step took longer than the connector waits.
    Timeout,
    Io(std::io::Error),
    /// Bridge's gRPC service: unreachable, or a call it refused.
    Bridge(String),
    /// The SMTP server or the connection to it.
    Smtp(String),
    /// The account is not signed in yet; the user has to answer a sign-in step.
    NeedsUser,
    Database(rusqlite::Error),
    NotFound(String),
    Invalid(String),
}

impl Error {
    /// Whether the IMAP connection is no longer usable, so it has to be opened again.
    pub fn breaks_connection(&self) -> bool {
        use async_imap::error::Error as Imap;
        match self {
            Error::Imap(Imap::Io(_) | Imap::ConnectionLost | Imap::Parse(_)) => true,
            Error::Io(_) | Error::Timeout => true,
            _ => false,
        }
    }

    pub fn to_envelope_error(&self) -> EnvelopeError {
        let code = match self {
            Error::NotFound(_) => ErrorCode::NotFound,
            Error::Invalid(_) => ErrorCode::Invalid,
            Error::Timeout => ErrorCode::Timeout,
            Error::Imap(_) | Error::Io(_) | Error::Bridge(_) | Error::Smtp(_) => ErrorCode::Unavailable,
            Error::NeedsUser => ErrorCode::NeedsUser,
            Error::Database(_) => ErrorCode::Internal,
        };
        let mut error = EnvelopeError::new(code, self.to_string());
        error.retry = self.breaks_connection();
        error
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Imap(error) => write!(formatter, "imap: {error}"),
            Error::Timeout => write!(formatter, "the IMAP server or Bridge did not answer in time"),
            Error::Io(error) => write!(formatter, "io: {error}"),
            Error::Bridge(what) => write!(formatter, "bridge: {what}"),
            Error::Smtp(what) => write!(formatter, "smtp: {what}"),
            Error::NeedsUser => write!(formatter, "the account needs the user to sign in"),
            Error::Database(error) => write!(formatter, "database: {error}"),
            Error::NotFound(what) => write!(formatter, "not found: {what}"),
            Error::Invalid(what) => write!(formatter, "invalid: {what}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<async_imap::error::Error> for Error {
    fn from(error: async_imap::error::Error) -> Self {
        Error::Imap(error)
    }
}

impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        Error::Io(error)
    }
}

impl From<rusqlite::Error> for Error {
    fn from(error: rusqlite::Error) -> Self {
        Error::Database(error)
    }
}

/// Writes one line to stderr, which the runner collects. Never a body, a secret or mail content.
pub fn log(line: &str) {
    eprintln!("conn-proton: {line}");
}
