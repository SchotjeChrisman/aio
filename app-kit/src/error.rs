use std::fmt;

use aio_protocol::envelope::{EnvelopeError, ErrorCode};

#[derive(Debug)]
pub enum Error {
    /// The app's own SQLite copy failed.
    Database(rusqlite::Error),
    /// The copy was written by a newer version of the app; running on would lose data.
    NewerSchema { found: i64, known: i64 },
    /// A connector or the runner answered with an error.
    Remote(EnvelopeError),
    /// A message, a param or the config did not have the expected shape.
    Invalid(String),
    /// The screen or item asked for does not exist.
    NotFound(String),
    Io(std::io::Error),
}

impl Error {
    /// How the error is answered to the runner.
    pub fn to_envelope_error(&self) -> EnvelopeError {
        match self {
            Error::Remote(error) => error.clone(),
            Error::Invalid(_) => EnvelopeError::new(ErrorCode::Invalid, self.to_string()),
            Error::NotFound(_) => EnvelopeError::new(ErrorCode::NotFound, self.to_string()),
            Error::Database(_) | Error::NewerSchema { .. } | Error::Io(_) => {
                EnvelopeError::new(ErrorCode::Internal, self.to_string())
            }
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Database(error) => write!(formatter, "database: {error}"),
            Error::NewerSchema { found, known } => write!(
                formatter,
                "the database has schema version {found}, newer than the {known} this app knows"
            ),
            Error::Remote(error) => write!(formatter, "{:?}: {}", error.code, error.message),
            Error::Invalid(what) => write!(formatter, "invalid: {what}"),
            Error::NotFound(what) => write!(formatter, "not found: {what}"),
            Error::Io(error) => write!(formatter, "io: {error}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<rusqlite::Error> for Error {
    fn from(error: rusqlite::Error) -> Self {
        Error::Database(error)
    }
}

impl From<EnvelopeError> for Error {
    fn from(error: EnvelopeError) -> Self {
        Error::Remote(error)
    }
}

impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        Error::Io(error)
    }
}
