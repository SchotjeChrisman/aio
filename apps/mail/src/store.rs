//! Reading and writing the Mail app's copy (schema.rs).

use std::collections::{HashMap, HashSet};

use aio_app::Error;
use aio_protocol::mail::{MailAddress, MailDraft, MailHeader, SyncChanges};
use rusqlite::{Connection, OptionalExtension, Transaction, params};

use crate::time::parse_rfc3339;

pub const INBOX: &str = "INBOX";
// ponytail: the inbox shows the newest threads only; paging comes when a mailbox outgrows it.
const INBOX_WINDOW: i64 = 200;
/// How many recent mails the compose screen's address suggestions are drawn from.
// ponytail: a scan of recent headers; a people table comes with Contacts.
const CORRESPONDENT_WINDOW: i64 = 500;

/// A new message's content, fetched before the sync's transaction.
pub struct Body {
    pub text: String,
    pub html: Option<String>,
}

pub struct ThreadSummary {
    pub id: i64,
    pub first: MailHeader,
    pub latest: MailHeader,
    pub latest_date: i64,
    pub unread: bool,
}

pub struct StoredMessage {
    pub header: MailHeader,
    pub date: i64,
    pub seen: bool,
    pub text: String,
}

pub fn cursor(connection: &Connection, folder: &str) -> Result<Option<String>, Error> {
    let cursor = connection
        .query_row("SELECT cursor FROM cursors WHERE folder = ?1", [folder], |row| row.get(0))
        .optional()?;
    Ok(cursor)
}

pub fn present_ids(connection: &Connection, folder: &str) -> Result<HashSet<String>, Error> {
    let mut statement = connection.prepare("SELECT remote_id FROM messages WHERE folder = ?1 AND removed = 0")?;
    let ids = statement.query_map([folder], |row| row.get(0))?.collect::<Result<_, _>>()?;
    Ok(ids)
}

/// Stores one sync's changes and its next cursor, in the caller's one transaction.
pub fn apply_sync(
    transaction: &Transaction<'_>,
    folder: &str,
    changes: &SyncChanges,
    bodies: &HashMap<String, Body>,
) -> Result<(), Error> {
    if changes.reset {
        transaction.execute("UPDATE messages SET removed = 1 WHERE folder = ?1 AND removed = 0", [folder])?;
    }
    for header in &changes.changed {
        store_header(transaction, header, bodies)?;
    }
    for id in &changes.removed {
        transaction.execute(
            "UPDATE messages SET removed = 1 WHERE folder = ?1 AND remote_id = ?2 AND removed = 0",
            [folder, id],
        )?;
    }
    transaction.execute(
        "INSERT INTO cursors (folder, cursor) VALUES (?1, ?2)
         ON CONFLICT (folder) DO UPDATE SET cursor = excluded.cursor",
        [folder, &changes.cursor],
    )?;
    Ok(())
}

fn store_header(transaction: &Transaction<'_>, header: &MailHeader, bodies: &HashMap<String, Body>) -> Result<(), Error> {
    let date = parse_rfc3339(&header.date).unwrap_or_else(|| {
        // A date the screens cannot place must not stop the sync; it sorts as oldest.
        eprintln!("app-mail: a message with an unreadable date is stored as the oldest");
        0
    });
    let header_json = serde_json::to_string(header).expect("a mail header serialises");
    let updated = transaction.execute(
        "UPDATE messages SET header = ?1, date = ?2, seen = ?3
         WHERE folder = ?4 AND remote_id = ?5 AND removed = 0",
        params![header_json, date, header.seen, header.folder, header.id],
    )?;
    if updated > 0 {
        return Ok(());
    }
    let body = bodies
        .get(&header.id)
        .ok_or_else(|| Error::Invalid(format!("no body fetched for new message {}", header.id)))?;
    let thread = thread_for(transaction, header)?;
    transaction.execute(
        "INSERT INTO messages (remote_id, folder, thread, date, seen, header, text, html)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![header.id, header.folder, thread, date, header.seen, header_json, body.text, body.html],
    )?;
    Ok(())
}

fn thread_for(transaction: &Transaction<'_>, header: &MailHeader) -> Result<i64, Error> {
    let root = thread_root(header);
    transaction.execute("INSERT INTO threads (root) VALUES (?1) ON CONFLICT (root) DO NOTHING", [&root])?;
    let id = transaction.query_row("SELECT id FROM threads WHERE root = ?1", [&root], |row| row.get(0))?;
    Ok(id)
}

/// The root of the References chain: the first reference, else In-Reply-To, else the
/// message's own Message-ID.
pub fn thread_root(header: &MailHeader) -> String {
    header
        .references
        .first()
        .or(header.in_reply_to.as_ref())
        .or(header.message_id.as_ref())
        .cloned()
        // Without any Message-ID the message is a thread of its own.
        .unwrap_or_else(|| format!("{}/{}", header.folder, header.id))
}

/// The present messages of `thread` whose seen flag differs from `seen`: (row, remote id).
pub fn messages_to_flag(connection: &Connection, thread: i64, seen: bool) -> Result<Vec<(i64, String)>, Error> {
    let mut statement = connection.prepare(
        "SELECT id, remote_id FROM messages WHERE thread = ?1 AND removed = 0 AND seen != ?2 ORDER BY date, id",
    )?;
    let rows = statement
        .query_map(params![thread, seen], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<Result<_, _>>()?;
    Ok(rows)
}

pub fn set_seen(transaction: &Transaction<'_>, rows: &[i64], seen: bool) -> Result<(), Error> {
    for row in rows {
        transaction.execute("UPDATE messages SET seen = ?1 WHERE id = ?2", params![seen, row])?;
    }
    Ok(())
}

/// The inbox's threads, newest first, each summed up from its inbox messages: a reply the
/// user sent is in the thread but not in the inbox row.
pub fn inbox_threads(connection: &Connection) -> Result<Vec<ThreadSummary>, Error> {
    let mut statement = connection.prepare(
        "SELECT m.thread, MAX(m.date) AS latest_date, MAX(m.seen = 0),
                (SELECT header FROM messages l WHERE l.thread = m.thread AND l.folder = ?1 AND l.removed = 0
                 ORDER BY l.date DESC, l.id DESC LIMIT 1),
                (SELECT header FROM messages f WHERE f.thread = m.thread AND f.removed = 0
                 ORDER BY f.date, f.id LIMIT 1)
         FROM messages m
         WHERE m.folder = ?1 AND m.removed = 0
         GROUP BY m.thread
         ORDER BY latest_date DESC, m.thread DESC
         LIMIT ?2",
    )?;
    let rows = statement
        .query_map(params![INBOX, INBOX_WINDOW], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get::<_, String>(3)?, row.get::<_, String>(4)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    rows.into_iter()
        .map(|(id, latest_date, unread, latest, first)| {
            Ok(ThreadSummary { id, latest_date, unread, latest: parse_header(&latest)?, first: parse_header(&first)? })
        })
        .collect()
}

/// A thread's present messages, oldest first; none when the thread does not exist.
pub fn thread_messages(connection: &Connection, thread: i64) -> Result<Vec<StoredMessage>, Error> {
    let mut statement = connection.prepare(
        "SELECT header, date, seen, text FROM messages WHERE thread = ?1 AND removed = 0 ORDER BY date, id",
    )?;
    let rows = statement
        .query_map([thread], |row| {
            Ok((row.get::<_, String>(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    rows.into_iter()
        .map(|(header, date, seen, text)| Ok(StoredMessage { header: parse_header(&header)?, date, seen, text }))
        .collect()
}

/// The thread whose root is `root`, if one exists.
pub fn thread_with_root(connection: &Connection, root: &str) -> Result<Option<i64>, Error> {
    let thread = connection.query_row("SELECT id FROM threads WHERE root = ?1", [root], |row| row.get(0)).optional()?;
    Ok(thread)
}

/// A mail the server took, as the app stored it when `mail.send` was done.
pub struct SentMail {
    pub draft: MailDraft,
    pub date: i64,
}

pub fn record_sent(
    transaction: &Transaction<'_>,
    action: &str,
    thread: Option<i64>,
    message_id: &str,
    draft: &MailDraft,
    date: i64,
) -> Result<(), Error> {
    let draft = serde_json::to_string(draft).expect("a draft serialises");
    transaction.execute(
        "INSERT INTO sent (action, thread, message_id, draft, date) VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT (action) DO NOTHING",
        params![action, thread, message_id, draft, date],
    )?;
    Ok(())
}

/// The sent mails of `thread` (`None`: new mails and forwards) whose copy in the Sent
/// folder has not synced yet, oldest first.
pub fn sent_not_synced(connection: &Connection, thread: Option<i64>) -> Result<Vec<SentMail>, Error> {
    let mut statement = connection.prepare(
        "SELECT draft, date FROM sent s
         WHERE s.thread IS ?1 AND NOT EXISTS (
             SELECT 1 FROM messages m WHERE m.removed = 0 AND json_extract(m.header, '$.message_id') = s.message_id)
         ORDER BY date, action",
    )?;
    let rows = statement
        .query_map([thread], |row| Ok((row.get::<_, String>(0)?, row.get(1)?)))?
        .collect::<Result<Vec<_>, _>>()?;
    rows.into_iter().map(|(draft, date)| Ok(SentMail { draft: parse_draft(&draft)?, date })).collect()
}

/// The latest mail sent in `thread` (`None`: new mails and forwards), with how many there
/// are: each one starts a fresh draft on the screens that write there.
pub fn latest_sent(connection: &Connection, thread: Option<i64>) -> Result<(i64, Option<SentMail>), Error> {
    let count = connection.query_row("SELECT COUNT(*) FROM sent WHERE thread IS ?1", [thread], |row| row.get(0))?;
    let latest: Option<(String, i64)> = connection
        .query_row(
            "SELECT draft, date FROM sent WHERE thread IS ?1 ORDER BY date DESC, action DESC LIMIT 1",
            [thread],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    let latest = latest.map(|(draft, date)| Ok::<_, Error>(SentMail { draft: parse_draft(&draft)?, date })).transpose()?;
    Ok((count, latest))
}

/// Everyone in the recent mail, newest first, each address once, without the user.
pub fn correspondents(connection: &Connection, me: &str) -> Result<Vec<MailAddress>, Error> {
    let mut statement =
        connection.prepare("SELECT header FROM messages WHERE removed = 0 ORDER BY date DESC, id DESC LIMIT ?1")?;
    let headers = statement
        .query_map([CORRESPONDENT_WINDOW], |row| row.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    let mut seen = HashSet::new();
    let mut people = Vec::new();
    for header in headers {
        let header = parse_header(&header)?;
        for address in std::iter::once(header.from).chain(header.to).chain(header.cc) {
            let key = address.address.to_ascii_lowercase();
            if key != me.to_ascii_lowercase() && seen.insert(key) {
                people.push(address);
            }
        }
    }
    Ok(people)
}

fn parse_draft(json: &str) -> Result<MailDraft, Error> {
    serde_json::from_str(json).map_err(|_| Error::Invalid("a stored draft does not have the expected shape".into()))
}

fn parse_header(json: &str) -> Result<MailHeader, Error> {
    serde_json::from_str(json).map_err(|_| Error::Invalid("a stored mail header does not have the expected shape".into()))
}

#[cfg(test)]
mod tests {
    use aio_protocol::mail::MailAddress;

    use super::*;

    fn header(message_id: Option<&str>, in_reply_to: Option<&str>, references: &[&str]) -> MailHeader {
        MailHeader {
            id: "7".into(),
            folder: INBOX.into(),
            message_id: message_id.map(Into::into),
            in_reply_to: in_reply_to.map(Into::into),
            references: references.iter().map(|reference| reference.to_string()).collect(),
            from: MailAddress { name: None, address: "ada@example.org".into() },
            to: Vec::new(),
            cc: Vec::new(),
            subject: "Hello".into(),
            date: "2026-12-14T09:00:00Z".into(),
            seen: false,
        }
    }

    #[test]
    fn the_thread_root_is_the_first_reference_then_in_reply_to_then_the_own_id() {
        assert_eq!(thread_root(&header(Some("c@x"), Some("b@x"), &["a@x", "b@x"])), "a@x");
        assert_eq!(thread_root(&header(Some("c@x"), Some("b@x"), &[])), "b@x");
        assert_eq!(thread_root(&header(Some("c@x"), None, &[])), "c@x");
        assert_eq!(thread_root(&header(None, None, &[])), "INBOX/7");
    }
}
