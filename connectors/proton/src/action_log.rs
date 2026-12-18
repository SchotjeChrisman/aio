//! The record that makes a change apply once (SPEC 7.2, Rule 5): `started` is written before
//! the IMAP server is asked, `done` with the result after (`actions.sqlite`).

use std::path::Path;
use std::sync::Mutex;

use aio_protocol::mail::ChangeResult;
use rusqlite::{Connection, OptionalExtension, params};

use crate::database::open_durable;
use crate::error::Error;

const STARTED: &str = "started";
const DONE: &str = "done";

pub struct ActionLog {
    connection: Mutex<Connection>,
}

/// What the log knew of an action id when it was asked to start it.
#[derive(Debug, PartialEq)]
pub enum Start {
    /// New: recorded `started`, go ahead.
    Begun,
    /// An earlier try started and never recorded its end.
    AlreadyStarted,
    AlreadyDone(ChangeResult),
}

impl ActionLog {
    pub fn open(path: &Path) -> Result<Self, Error> {
        let connection = open_durable(path)?;
        connection.execute_batch(
            "CREATE TABLE IF NOT EXISTS actions (
                 id TEXT PRIMARY KEY,
                 state TEXT NOT NULL,
                 result TEXT
             );",
        )?;
        Ok(ActionLog { connection: Mutex::new(connection) })
    }

    /// The stored outcome of `id`, if it was ever started.
    pub fn earlier(&self, id: &str) -> Result<Option<Start>, Error> {
        let connection = self.connection.lock().expect("the action log lock");
        let row: Option<(String, Option<String>)> = connection
            .query_row("SELECT state, result FROM actions WHERE id = ?1", [id], |row| Ok((row.get(0)?, row.get(1)?)))
            .optional()?;
        let Some((state, result)) = row else { return Ok(None) };
        if state != DONE {
            return Ok(Some(Start::AlreadyStarted));
        }
        let result = result.ok_or_else(|| Error::Invalid(format!("action {id} is done without a result")))?;
        let result = serde_json::from_str(&result).map_err(|error| Error::Invalid(format!("action {id}: {error}")))?;
        Ok(Some(Start::AlreadyDone(result)))
    }

    /// Records `started` for a new id; an id seen before is left as it is.
    pub fn start(&self, id: &str) -> Result<Start, Error> {
        let inserted = {
            let connection = self.connection.lock().expect("the action log lock");
            connection.execute("INSERT OR IGNORE INTO actions (id, state) VALUES (?1, ?2)", params![id, STARTED])?
        };
        if inserted == 1 {
            return Ok(Start::Begun);
        }
        Ok(self.earlier(id)?.expect("an id that was not inserted is stored"))
    }

    pub fn finish(&self, id: &str, result: &ChangeResult) -> Result<(), Error> {
        let result = serde_json::to_string(result).expect("a change result serialises");
        let connection = self.connection.lock().expect("the action log lock");
        connection.execute("UPDATE actions SET state = ?2, result = ?3 WHERE id = ?1", params![id, DONE, result])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use aio_protocol::link::ActionStatus;

    use super::*;
    use crate::database::tests::TemporaryFolder;

    #[test]
    fn an_id_starts_once_and_then_answers_its_stored_state() {
        let folder = TemporaryFolder::new();
        let path = folder.path().join("actions.sqlite");
        let log = ActionLog::open(&path).unwrap();
        assert_eq!(log.earlier("a").unwrap(), None);
        assert_eq!(log.start("a").unwrap(), Start::Begun);
        assert_eq!(log.start("a").unwrap(), Start::AlreadyStarted);

        let done = ChangeResult { status: ActionStatus::Done };
        log.finish("a", &done).unwrap();
        drop(log);
        let reopened = ActionLog::open(&path).unwrap();
        assert_eq!(reopened.start("a").unwrap(), Start::AlreadyDone(done));
    }
}
