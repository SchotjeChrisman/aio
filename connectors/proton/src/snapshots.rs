//! A folder's UIDs and \Seen flags at each sync, for servers without QRESYNC: the next sync
//! compares against the snapshot its cursor names (`sync.sqlite`).
//!
//! ponytail: a whole copy per sync; per-UID change rows if folders grow past ~100 000 mails.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Mutex;

use rusqlite::{Connection, OptionalExtension, params};

use crate::database::open_durable;
use crate::error::Error;

/// An app may sync with a cursor one or two syncs old if it lost the latest answer.
const SNAPSHOTS_KEPT_PER_FOLDER: i64 = 3;

/// UID to \Seen.
pub type Flags = BTreeMap<u32, bool>;

pub struct SnapshotStore {
    connection: Mutex<Connection>,
}

impl SnapshotStore {
    pub fn open(path: &Path) -> Result<Self, Error> {
        let connection = open_durable(path)?;
        connection.execute_batch(
            "CREATE TABLE IF NOT EXISTS snapshots (
                 number INTEGER PRIMARY KEY AUTOINCREMENT,
                 id TEXT NOT NULL UNIQUE,
                 folder TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS snapshot_flags (
                 snapshot INTEGER NOT NULL REFERENCES snapshots(number) ON DELETE CASCADE,
                 uid INTEGER NOT NULL,
                 seen INTEGER NOT NULL,
                 PRIMARY KEY (snapshot, uid)
             );",
        )?;
        Ok(SnapshotStore { connection: Mutex::new(connection) })
    }

    /// The flags stored under `id`, or nothing if it was pruned or never stored here.
    pub fn load(&self, id: &str) -> Result<Option<Flags>, Error> {
        let connection = self.connection.lock().expect("the snapshot store lock");
        let number: Option<i64> = connection
            .query_row("SELECT number FROM snapshots WHERE id = ?1", [id], |row| row.get(0))
            .optional()?;
        let Some(number) = number else { return Ok(None) };
        let mut statement = connection.prepare("SELECT uid, seen FROM snapshot_flags WHERE snapshot = ?1")?;
        let flags = statement
            .query_map([number], |row| Ok((row.get::<_, u32>(0)?, row.get::<_, bool>(1)?)))?
            .collect::<Result<Flags, _>>()?;
        Ok(Some(flags))
    }

    /// Stores `flags` as the folder's newest snapshot and returns its id.
    pub fn save(&self, folder: &str, flags: &Flags) -> Result<String, Error> {
        let id = uuid::Uuid::now_v7().to_string();
        let mut connection = self.connection.lock().expect("the snapshot store lock");
        let transaction = connection.transaction()?;
        transaction.execute("INSERT INTO snapshots (id, folder) VALUES (?1, ?2)", params![id, folder])?;
        let number = transaction.last_insert_rowid();
        {
            let mut insert = transaction.prepare("INSERT INTO snapshot_flags (snapshot, uid, seen) VALUES (?1, ?2, ?3)")?;
            for (uid, seen) in flags {
                insert.execute(params![number, uid, seen])?;
            }
        }
        transaction.execute(
            "DELETE FROM snapshots WHERE folder = ?1 AND number NOT IN
                 (SELECT number FROM snapshots WHERE folder = ?1 ORDER BY number DESC LIMIT ?2)",
            params![folder, SNAPSHOTS_KEPT_PER_FOLDER],
        )?;
        transaction.commit()?;
        Ok(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::tests::TemporaryFolder;

    #[test]
    fn a_saved_snapshot_loads_back_until_it_is_pruned() {
        let folder = TemporaryFolder::new();
        let store = SnapshotStore::open(&folder.path().join("sync.sqlite")).unwrap();
        let first = store.save("INBOX", &Flags::from([(1, true), (2, false)])).unwrap();
        assert_eq!(store.load(&first).unwrap(), Some(Flags::from([(1, true), (2, false)])));
        assert_eq!(store.load("unknown").unwrap(), None);

        let other_folder = store.save("Archive", &Flags::new()).unwrap();
        for _ in 0..SNAPSHOTS_KEPT_PER_FOLDER {
            store.save("INBOX", &Flags::new()).unwrap();
        }
        assert_eq!(store.load(&first).unwrap(), None, "pruned after three newer INBOX snapshots");
        assert_eq!(store.load(&other_folder).unwrap(), Some(Flags::new()), "another folder's snapshot stays");
    }
}
