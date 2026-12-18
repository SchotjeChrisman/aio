//! What every app is built on: the socket, registration, screens, actions and its SQLite copy (SPEC 5.6).

mod app;
mod context;
mod database;
pub mod document;
mod error;
pub mod messages;
mod routes;
mod runtime;
#[cfg(any(test, feature = "test-kit"))]
mod temp_data_dir;
#[cfg(any(test, feature = "test-kit"))]
pub mod test_kit;

pub use app::App;
pub use context::Context;
pub use database::DATABASE_FILE;
pub use error::Error;
pub use routes::RouteParams;
pub use runtime::{data_dir, read_config, run};
#[cfg(any(test, feature = "test-kit"))]
pub use temp_data_dir::TempDataDir;

/// Logs envelope metadata and errors only, never bodies, secrets or mail content.
pub(crate) fn log(line: &str) {
    eprintln!("aio-app: {line}");
}

#[cfg(test)]
mod tests;
