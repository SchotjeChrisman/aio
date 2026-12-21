//! `runner/actions.sqlite`: every action id a client sent, so each is applied once (SPEC 7.2,
//! Rule 5). A row moves from `received` to `forwarded` to its result, and is kept for good.
//! A secret action's row keeps no params and is never forwarded again (SPEC 5.3).

use std::collections::BTreeMap;
use std::path::Path;

use aio_protocol::link::{ActionMessage, ActionStatus, ResultMessage};
use rusqlite::{Connection, params};
use serde_json::Value;

use crate::BoxError;

/// Rows younger than this are forwarded again after a restart; older ones become `unknown`,
/// so nothing stale goes out without the user (SPEC 7.2).
pub const REPLAY_WINDOW_MS: i64 = 24 * 60 * 60 * 1000;

const RECEIVED: &str = "received";
const FORWARDED: &str = "forwarded";

/// What a secret action's row holds in place of its params.
const NO_PARAMS: &str = "{}";

/// Each entry takes the store from the version of its index to the next (`user_version`).
const MIGRATIONS: [&str; 2] = [
    "CREATE TABLE IF NOT EXISTS actions (
        id TEXT PRIMARY KEY,
        screen TEXT NOT NULL,
        action TEXT NOT NULL,
        params TEXT NOT NULL,
        base INTEGER,
        state TEXT NOT NULL,
        reason TEXT,
        received_at INTEGER NOT NULL
    ) STRICT;",
    "ALTER TABLE actions ADD COLUMN secret INTEGER NOT NULL DEFAULT 0;",
];

pub struct ActionStore {
    connection: Connection,
}

/// An action as stored, enough to forward it again.
#[derive(Debug, Clone, PartialEq)]
pub struct StoredAction {
    pub id: String,
    pub screen: String,
    pub action: String,
    pub params: BTreeMap<String, Value>,
    pub base: Option<u64>,
}

#[derive(Debug, PartialEq)]
pub enum Arrival {
    /// First time this id arrived: it is stored as `received`.
    New,
    /// Seen before and not finished yet.
    InProgress,
    Finished(ResultMessage),
}

impl ActionStore {
    pub fn open(path: &Path) -> Result<Self, BoxError> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let connection = Connection::open(path)?;
        connection.pragma_update(None, "journal_mode", "WAL")?;
        connection.pragma_update(None, "synchronous", "FULL")?;
        migrate(&connection)?;
        Ok(Self { connection })
    }

    /// `secret`: the action's params hold secrets, so they are not stored.
    pub fn receive(&self, message: &ActionMessage, secret: bool, now_ms: i64) -> rusqlite::Result<Arrival> {
        let params = if secret {
            NO_PARAMS.to_owned()
        } else {
            serde_json::to_string(&message.params).expect("JSON values always serialise")
        };
        let base = message.base.map(i64::try_from).transpose().map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))?;
        let inserted = self.connection.execute(
            "INSERT INTO actions (id, screen, action, params, base, state, received_at, secret)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8) ON CONFLICT (id) DO NOTHING",
            params![message.id, message.screen, message.action, params, base, RECEIVED, now_ms, secret],
        )?;
        if inserted == 1 {
            return Ok(Arrival::New);
        }
        let (state, reason): (String, Option<String>) = self.connection.query_row(
            "SELECT state, reason FROM actions WHERE id = ?1",
            [&message.id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        Ok(match status_from_state(&state) {
            Some(status) => Arrival::Finished(ResultMessage { id: message.id.clone(), status, reason }),
            None => Arrival::InProgress,
        })
    }

    pub fn mark_forwarded(&self, id: &str) -> rusqlite::Result<()> {
        self.connection.execute("UPDATE actions SET state = ?2 WHERE id = ?1", params![id, FORWARDED])?;
        Ok(())
    }

    pub fn finish(&self, result: &ResultMessage) -> rusqlite::Result<()> {
        self.connection.execute(
            "UPDATE actions SET state = ?2, reason = ?3 WHERE id = ?1",
            params![result.id, state_of(result.status), result.reason],
        )?;
        Ok(())
    }

    /// After a restart: unfinished rows older than the replay window, and unfinished secret
    /// ones, whose params were never kept, become `unknown`; the others are returned to be
    /// forwarded again.
    pub fn recover(&self, now_ms: i64) -> rusqlite::Result<Vec<StoredAction>> {
        self.connection.execute(
            "UPDATE actions SET state = ?1, reason = ?2
             WHERE state IN (?3, ?4) AND (received_at < ?5 OR secret = 1)",
            params![
                state_of(ActionStatus::Unknown),
                "not finished before the runner stopped",
                RECEIVED,
                FORWARDED,
                now_ms - REPLAY_WINDOW_MS
            ],
        )?;
        let mut statement = self.connection.prepare(
            "SELECT id, screen, action, params, base FROM actions WHERE state IN (?1, ?2) ORDER BY received_at",
        )?;
        let rows = statement.query_map([RECEIVED, FORWARDED], |row| {
            let params: String = row.get(3)?;
            let base: Option<i64> = row.get(4)?;
            Ok(StoredAction {
                id: row.get(0)?,
                screen: row.get(1)?,
                action: row.get(2)?,
                params: serde_json::from_str(&params)
                    .map_err(|error| rusqlite::Error::FromSqlConversionFailure(3, rusqlite::types::Type::Text, Box::new(error)))?,
                base: base
                    .map(u64::try_from)
                    .transpose()
                    .map_err(|error| rusqlite::Error::FromSqlConversionFailure(4, rusqlite::types::Type::Integer, Box::new(error)))?,
            })
        })?;
        rows.collect()
    }

    #[cfg(test)]
    fn state(&self, id: &str) -> Option<String> {
        use rusqlite::OptionalExtension;
        self.connection.query_row("SELECT state FROM actions WHERE id = ?1", [id], |row| row.get(0)).optional().unwrap()
    }
}

fn migrate(connection: &Connection) -> rusqlite::Result<()> {
    let found: i64 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
    for (version, migration) in (1_i64..).zip(MIGRATIONS) {
        if version <= found {
            continue;
        }
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(migration)?;
        transaction.pragma_update(None, "user_version", version)?;
        transaction.commit()?;
    }
    Ok(())
}

impl From<&ActionMessage> for StoredAction {
    fn from(message: &ActionMessage) -> Self {
        Self {
            id: message.id.clone(),
            screen: message.screen.clone(),
            action: message.action.clone(),
            params: message.params.clone(),
            base: message.base,
        }
    }
}

fn state_of(status: ActionStatus) -> &'static str {
    match status {
        ActionStatus::Done => "done",
        ActionStatus::Refused => "refused",
        ActionStatus::Failed => "failed",
        ActionStatus::Unknown => "unknown",
    }
}

fn status_from_state(state: &str) -> Option<ActionStatus> {
    [ActionStatus::Done, ActionStatus::Refused, ActionStatus::Failed, ActionStatus::Unknown]
        .into_iter()
        .find(|status| state_of(*status) == state)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> ActionStore {
        let path = std::env::temp_dir().join(format!("aio-actions-{}/actions.sqlite", uuid::Uuid::now_v7()));
        ActionStore::open(&path).unwrap()
    }

    fn action(id: &str) -> ActionMessage {
        ActionMessage {
            id: id.into(),
            screen: "mail/inbox".into(),
            action: "mail.mark_read".into(),
            params: BTreeMap::from([("thread".into(), Value::from("42"))]),
            base: Some(3),
        }
    }

    #[test]
    fn an_id_is_new_once_then_in_progress_then_finished() {
        let store = store();
        assert_eq!(store.receive(&action("a"), false, 0).unwrap(), Arrival::New);
        assert_eq!(store.receive(&action("a"), false, 1).unwrap(), Arrival::InProgress);
        store.mark_forwarded("a").unwrap();
        assert_eq!(store.receive(&action("a"), false, 2).unwrap(), Arrival::InProgress);
        let done = ResultMessage { id: "a".into(), status: ActionStatus::Done, reason: None };
        store.finish(&done).unwrap();
        assert_eq!(store.receive(&action("a"), false, 3).unwrap(), Arrival::Finished(done));
    }

    #[test]
    fn recovery_replays_young_rows_and_gives_up_on_old_ones() {
        let store = store();
        let now = 100 * REPLAY_WINDOW_MS;
        store.receive(&action("old"), false, now - REPLAY_WINDOW_MS - 1).unwrap();
        store.receive(&action("young"), false, now - 1000).unwrap();
        store.mark_forwarded("young").unwrap();
        store.receive(&action("finished"), false, now - 1000).unwrap();
        store.finish(&ResultMessage { id: "finished".into(), status: ActionStatus::Done, reason: None }).unwrap();

        assert_eq!(store.recover(now).unwrap(), vec![StoredAction::from(&action("young"))]);
        assert_eq!(store.state("old").as_deref(), Some("unknown"));
        assert_eq!(store.state("finished").as_deref(), Some("done"));
    }

    #[test]
    fn a_secret_action_keeps_no_params_and_is_never_replayed() {
        let store = store();
        let mut sign_in = action("sign-in");
        sign_in.params = BTreeMap::from([("password".into(), Value::from("hunter2"))]);
        assert_eq!(store.receive(&sign_in, true, 0).unwrap(), Arrival::New);
        store.mark_forwarded("sign-in").unwrap();
        let params: String = store
            .connection
            .query_row("SELECT params FROM actions WHERE id = 'sign-in'", [], |row| row.get(0))
            .unwrap();
        assert_eq!(params, NO_PARAMS);

        assert_eq!(store.recover(1000).unwrap(), vec![]);
        assert_eq!(store.state("sign-in").as_deref(), Some("unknown"));
    }

    #[test]
    fn a_store_from_before_secret_actions_is_migrated() {
        let path = std::env::temp_dir().join(format!("aio-actions-{}/actions.sqlite", uuid::Uuid::now_v7()));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        Connection::open(&path).unwrap().execute_batch(MIGRATIONS[0]).unwrap();
        let store = ActionStore::open(&path).unwrap();
        assert_eq!(store.receive(&action("a"), true, 0).unwrap(), Arrival::New);
        assert_eq!(store.recover(1).unwrap(), vec![]);
    }
}
