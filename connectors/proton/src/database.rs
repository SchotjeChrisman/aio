//! The connector's SQLite files, durable across a sudden stop (SPEC 1).

use std::path::Path;

use rusqlite::Connection;

use crate::error::Error;

pub fn open_durable(path: &Path) -> Result<Connection, Error> {
    let connection = Connection::open(path)?;
    connection.pragma_update(None, "journal_mode", "WAL")?;
    connection.pragma_update(None, "synchronous", "FULL")?;
    connection.pragma_update(None, "foreign_keys", true)?;
    Ok(connection)
}

#[cfg(test)]
pub mod tests {
    use std::path::{Path, PathBuf};

    /// A folder under the system's temporary folder, removed when dropped.
    pub struct TemporaryFolder(PathBuf);

    impl TemporaryFolder {
        pub fn new() -> Self {
            let path = std::env::temp_dir().join(format!("conn-proton-{}", uuid::Uuid::now_v7()));
            std::fs::create_dir_all(&path).expect("a temporary folder");
            TemporaryFolder(path)
        }

        pub fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TemporaryFolder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}
