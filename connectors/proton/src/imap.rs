//! The IMAP commands the connector uses, on one logged-in session.
//!
//! FETCH, STORE and LIST are sent as raw commands and their responses read one by one, because
//! async-imap's own versions hand back `Stream`s (which need the futures crate, not a workspace
//! dependency) and drop the `VANISHED` responses QRESYNC sync relies on.

use std::ops::RangeInclusive;

use async_imap::imap_proto::{AttributeValue, MailboxDatum, NameAttribute, Response, Status};
use tokio::net::TcpStream;

use crate::error::Error;

pub type Session = async_imap::Session<TcpStream>;

const SEEN_FLAG: &str = "\\Seen";

#[derive(Clone, Debug)]
pub struct ImapLogin {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub password: String,
}

/// The extensions sync uses when the server offers them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Extensions {
    pub condstore: bool,
    pub qresync: bool,
}

impl Extensions {
    pub const NONE: Extensions = Extensions { condstore: false, qresync: false };
}

/// A selected folder's identity and change counter.
#[derive(Clone, Copy, Debug)]
pub struct FolderState {
    pub validity: u32,
    /// HIGHESTMODSEQ, when CONDSTORE is in use.
    pub highest_modseq: Option<u64>,
}

/// One message from a FETCH.
#[derive(Clone, Debug, Default)]
pub struct Fetched {
    pub uid: u32,
    pub seen: bool,
    /// The INTERNALDATE, as the server wrote it.
    pub internal_date: Option<String>,
    /// The body section asked for: the header or the whole message.
    pub content: Option<Vec<u8>>,
}

#[derive(Debug, Default)]
pub struct FetchResult {
    pub messages: Vec<Fetched>,
    /// UIDs the server reported expunged (QRESYNC `VANISHED`).
    pub vanished: Vec<RangeInclusive<u32>>,
}

/// Opens a plain connection and logs in.
pub async fn connect(login: &ImapLogin) -> Result<Session, Error> {
    let stream = TcpStream::connect((login.host.as_str(), login.port)).await?;
    let mut client = async_imap::Client::new(stream);
    client.read_response().await?.ok_or(async_imap::error::Error::ConnectionLost)?;
    let session = client.login(&login.user, &login.password).await.map_err(|(error, _)| error)?;
    Ok(session)
}

/// Asks for the extensions sync can use and turns QRESYNC on; `allowed` limits them, so tests
/// can run the fallbacks against a server that has both.
pub async fn enable_extensions(session: &mut Session, allowed: Extensions) -> Result<Extensions, Error> {
    let offered = session.capabilities().await?;
    let extensions = Extensions {
        condstore: allowed.condstore && offered.has_str("CONDSTORE"),
        qresync: allowed.qresync && offered.has_str("QRESYNC"),
    };
    if extensions.qresync {
        run_collecting(session, "ENABLE QRESYNC", |_| {}).await?;
    }
    Ok(extensions)
}

/// Runs `command`, hands every untagged response to `each`, and ends at the command's own
/// completion; a NO or BAD completion is an error.
pub async fn run_collecting(session: &mut Session, command: &str, mut each: impl FnMut(&Response)) -> Result<(), Error> {
    let tag = session.run_command(command).await?;
    loop {
        let response = session.read_response().await?.ok_or(async_imap::error::Error::ConnectionLost)?;
        match response.parsed() {
            Response::Done { tag: done, status, outcome, .. } if *done == tag => {
                let information = outcome.information.as_deref().unwrap_or_default().to_string();
                return match status {
                    Status::Ok => Ok(()),
                    Status::No => Err(async_imap::error::Error::No(information).into()),
                    _ => Err(async_imap::error::Error::Bad(information).into()),
                };
            }
            other => each(other),
        }
    }
}

/// Every selectable folder.
pub async fn list_folders(session: &mut Session) -> Result<Vec<String>, Error> {
    let mut folders = Vec::new();
    run_collecting(session, "LIST \"\" \"*\"", |response| {
        if let Response::MailboxData(MailboxDatum::List(list)) = response
            && !list.name_attributes.contains(&NameAttribute::NoSelect)
        {
            folders.push(list.name.to_string());
        }
    })
    .await?;
    Ok(folders)
}

pub async fn select(session: &mut Session, folder: &str, extensions: Extensions) -> Result<FolderState, Error> {
    let mailbox = if extensions.condstore {
        session.select_condstore(folder).await?
    } else {
        session.select(folder).await?
    };
    let validity = mailbox
        .uid_validity
        .ok_or_else(|| Error::Invalid(format!("the server gave no UIDVALIDITY for {folder}")))?;
    let highest_modseq = if extensions.condstore { mailbox.highest_modseq } else { None };
    Ok(FolderState { validity, highest_modseq })
}

/// `UID FETCH <uids> <items> [<modifiers>]`, keeping only answers that carry a UID (a server
/// may add unasked FETCH responses for other messages).
pub async fn uid_fetch(session: &mut Session, uids: &str, items: &str, modifiers: Option<&str>) -> Result<FetchResult, Error> {
    let command = match modifiers {
        Some(modifiers) => format!("UID FETCH {uids} {items} ({modifiers})"),
        None => format!("UID FETCH {uids} {items}"),
    };
    let mut result = FetchResult::default();
    run_collecting(session, &command, |response| match response {
        Response::Fetch(_, attributes) => {
            if let Some(fetched) = fetched_from(attributes) {
                result.messages.push(fetched);
            }
        }
        Response::Vanished { uids, .. } => result.vanished.extend(uids.iter().cloned()),
        _ => {}
    })
    .await?;
    Ok(result)
}

fn fetched_from(attributes: &[AttributeValue]) -> Option<Fetched> {
    let mut fetched = Fetched::default();
    let mut uid = None;
    for attribute in attributes {
        match attribute {
            AttributeValue::Uid(value) => uid = Some(*value),
            AttributeValue::Flags(flags) => fetched.seen = flags.iter().any(|flag| flag == SEEN_FLAG),
            AttributeValue::InternalDate(date) => fetched.internal_date = Some(date.to_string()),
            AttributeValue::BodySection { data: Some(data), .. } => fetched.content = Some(data.to_vec()),
            _ => {}
        }
    }
    fetched.uid = uid?;
    Some(fetched)
}

/// Sets or clears \Seen on one message.
pub async fn store_seen(session: &mut Session, uid: u32, seen: bool) -> Result<(), Error> {
    let change = if seen { '+' } else { '-' };
    run_collecting(session, &format!("UID STORE {uid} {change}FLAGS.SILENT ({SEEN_FLAG})"), |_| {}).await
}

/// UIDs in IMAP's set syntax, consecutive ones as ranges ("1:3,7").
pub fn uid_set(sorted_uids: &[u32]) -> String {
    let mut ranges: Vec<(u32, u32)> = Vec::new();
    for &uid in sorted_uids {
        match ranges.last_mut() {
            Some((_, end)) if *end + 1 == uid => *end = uid,
            _ => ranges.push((uid, uid)),
        }
    }
    ranges
        .iter()
        .map(|(start, end)| if start == end { start.to_string() } else { format!("{start}:{end}") })
        .collect::<Vec<_>>()
        .join(",")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uid_sets_join_consecutive_uids_into_ranges() {
        assert_eq!(uid_set(&[1, 2, 3, 7, 9, 10]), "1:3,7,9:10");
        assert_eq!(uid_set(&[5]), "5");
        assert_eq!(uid_set(&[]), "");
    }
}
