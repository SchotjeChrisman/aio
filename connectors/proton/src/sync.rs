//! `mail.sync`: what changed in a folder since the app's cursor (SPEC 8.1).
//!
//! With QRESYNC the server says what changed (CHANGEDSINCE) and what was expunged (VANISHED).
//! Without it the connector compares the folder's UIDs and flags with the snapshot the cursor
//! names; CONDSTORE alone does not help there, because finding removals needs the full UID
//! list anyway and the same FETCH carries the flags.

use aio_protocol::mail::{MailHeader, SyncChanges};

use crate::command_connection::OpenSession;
use crate::cursor::Cursor;
use crate::error::Error;
use crate::imap::{self, Fetched, FolderState};
use crate::message_id::MessageId;
use crate::parse::{Listing, header_from_raw_header};
use crate::snapshots::{Flags, SnapshotStore};

const ALL_UIDS: &str = "1:*";
const HEADER_ITEMS: &str = "(UID FLAGS INTERNALDATE BODY.PEEK[HEADER])";
const FLAG_ITEMS: &str = "(UID FLAGS)";

pub async fn sync(open: &mut OpenSession, snapshots: &SnapshotStore, folder: &str, cursor: Option<&str>) -> Result<SyncChanges, Error> {
    let cursor = cursor.map(Cursor::decode).transpose()?;
    let state = imap::select(&mut open.session, folder, open.extensions).await?;
    let Some(cursor) = cursor else {
        return whole_folder(open, snapshots, folder, state, false).await;
    };
    if cursor.validity != state.validity {
        return whole_folder(open, snapshots, folder, state, true).await;
    }
    if open.extensions.qresync
        && let Some(modseq) = cursor.modseq
    {
        return changes_since(open, folder, state, &cursor, modseq).await;
    }
    if let Some(snapshot) = &cursor.snapshot
        && let Some(previous) = snapshots.load(snapshot)?
    {
        return changes_from_snapshot(open, snapshots, folder, state, &cursor, &previous).await;
    }
    // The cursor's history is gone (its snapshot was pruned, or QRESYNC went away).
    whole_folder(open, snapshots, folder, state, true).await
}

async fn whole_folder(open: &mut OpenSession, snapshots: &SnapshotStore, folder: &str, state: FolderState, reset: bool) -> Result<SyncChanges, Error> {
    let fetched = imap::uid_fetch(&mut open.session, ALL_UIDS, HEADER_ITEMS, None).await?;
    let highest_uid = fetched.messages.iter().map(|message| message.uid).max().unwrap_or(0);
    let snapshot = if open.extensions.qresync { None } else { Some(snapshots.save(folder, &flags_of(&fetched.messages))?) };
    let cursor = Cursor { validity: state.validity, highest_uid, modseq: state.highest_modseq, snapshot };
    Ok(SyncChanges { changed: headers(&fetched.messages, folder, state.validity), removed: Vec::new(), reset, cursor: cursor.encode() })
}

async fn changes_since(open: &mut OpenSession, folder: &str, state: FolderState, cursor: &Cursor, modseq: u64) -> Result<SyncChanges, Error> {
    let modifiers = format!("CHANGEDSINCE {modseq} VANISHED");
    let fetched = imap::uid_fetch(&mut open.session, ALL_UIDS, HEADER_ITEMS, Some(&modifiers)).await?;
    let highest_uid = fetched.messages.iter().map(|message| message.uid).fold(cursor.highest_uid, u32::max);
    // The app was never given UIDs above its cursor, and a server may report whole ranges.
    let removed = fetched
        .vanished
        .iter()
        .flat_map(|range| *range.start()..=(*range.end()).min(cursor.highest_uid))
        .map(|uid| MessageId { validity: state.validity, uid, folder: folder.into() }.encode())
        .collect();
    let next = Cursor { validity: state.validity, highest_uid, modseq: state.highest_modseq, snapshot: None };
    Ok(SyncChanges { changed: headers(&fetched.messages, folder, state.validity), removed, reset: false, cursor: next.encode() })
}

async fn changes_from_snapshot(
    open: &mut OpenSession,
    snapshots: &SnapshotStore,
    folder: &str,
    state: FolderState,
    cursor: &Cursor,
    previous: &Flags,
) -> Result<SyncChanges, Error> {
    let current = flags_of(&imap::uid_fetch(&mut open.session, ALL_UIDS, FLAG_ITEMS, None).await?.messages);
    let (changed_uids, removed_uids) = compare(previous, &current);
    let changed = if changed_uids.is_empty() {
        Vec::new()
    } else {
        imap::uid_fetch(&mut open.session, &imap::uid_set(&changed_uids), HEADER_ITEMS, None).await?.messages
    };
    let highest_uid = current.keys().copied().fold(cursor.highest_uid, u32::max);
    let snapshot = Some(snapshots.save(folder, &current)?);
    let next = Cursor { validity: state.validity, highest_uid, modseq: state.highest_modseq, snapshot };
    let removed = removed_uids
        .into_iter()
        .map(|uid| MessageId { validity: state.validity, uid, folder: folder.into() }.encode())
        .collect();
    Ok(SyncChanges { changed: headers(&changed, folder, state.validity), removed, reset: false, cursor: next.encode() })
}

/// UIDs that are new or whose \Seen changed, and UIDs that are gone, both in ascending order.
fn compare(previous: &Flags, current: &Flags) -> (Vec<u32>, Vec<u32>) {
    let changed = current.iter().filter(|(uid, seen)| previous.get(uid) != Some(seen)).map(|(uid, _)| *uid).collect();
    let removed = previous.keys().filter(|uid| !current.contains_key(uid)).copied().collect();
    (changed, removed)
}

fn flags_of(messages: &[Fetched]) -> Flags {
    messages.iter().map(|message| (message.uid, message.seen)).collect()
}

fn headers(messages: &[Fetched], folder: &str, validity: u32) -> Vec<MailHeader> {
    messages
        .iter()
        .filter_map(|message| {
            let raw_header = message.content.as_deref()?;
            let listing = Listing {
                id: MessageId { validity, uid: message.uid, folder: folder.into() }.encode(),
                folder,
                seen: message.seen,
                internal_date: message.internal_date.as_deref(),
            };
            Some(header_from_raw_header(listing, raw_header))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comparing_snapshots_finds_new_flipped_and_gone_messages() {
        let previous = Flags::from([(1, true), (2, false), (3, true), (4, false)]);
        let current = Flags::from([(1, true), (2, true), (4, false), (5, false)]);
        assert_eq!(compare(&previous, &current), (vec![2, 5], vec![3]));
        assert_eq!(compare(&current, &current), (vec![], vec![]));
    }
}
