//! `mail/thread/<id>`: a thread's mails, oldest first, with marking it read or unread.

/// Steps of the spacing scale, as the approved Opened mail screen spaces them.
const HEAD_GAP: u8 = 6;
const CONTENT_GAP: u8 = 14;
const MAIL_GAP: u8 = 12;

use std::collections::BTreeMap;

use aio_app::document::{call, document, element, state};
use aio_app::{Error, RouteParams};
use aio_protocol::catalog::{
    ColumnProps, Component, HeaderPlace, HeaderProps, IconButtonKind, IconButtonProps, MailProps, RowProps,
    ScreenProps, TextProps, TextSize,
};
use aio_protocol::mail::MailAddress;
use aio_protocol::screen::{ActionCall, Element, ScreenDocument};
use rusqlite::Connection;
use serde_json::{Value, json};

use crate::body::text_to_html;
use crate::inbox::display_name;
use crate::mark_read::MARK_READ;
use crate::store::{self, StoredMessage};
use crate::{Mail, time};

pub fn thread_screen(mail: &Mail, connection: &Connection, params: &RouteParams) -> Result<ScreenDocument, Error> {
    let id = params.get("id").unwrap_or_default();
    let thread: i64 = id.parse().map_err(|_| Error::NotFound(format!("thread {id}")))?;
    let messages = store::thread_messages(connection, thread)?;
    let Some(first) = messages.first() else {
        return Err(Error::NotFound(format!("thread {thread}")));
    };
    let unread = messages.iter().any(|message| !message.seen);
    let now = (mail.clock.now)();
    let count = if messages.len() == 1 { "1 mail".to_string() } else { format!("{} mails", messages.len()) };
    let shown: Vec<Value> = messages.iter().map(|message| mail_state(mail, message, now)).collect();
    let state_now = json!({
        "thread": {
            "subject": first.header.subject,
            "count": count,
            "unread": unread,
            "read": !unread,
            "messages": shown,
        }
    });

    let mut page = element(Component::Screen(ScreenProps {}));
    page.children = vec!["header".into(), "content".into()];
    if unread {
        page.on.insert("open".into(), mark_as(thread, true));
    }
    let mut content = column(CONTENT_GAP);
    content.children = vec!["head".into(), "mails".into()];
    let mut head = element(Component::Row(RowProps { gap: Some(HEAD_GAP) }));
    head.children = vec!["subject".into(), "count".into(), "mark_read".into(), "mark_unread".into()];
    // One element per mail rather than a List: a List has no gap between its items.
    let mut mails = column(MAIL_GAP);
    mails.children = (0..messages.len()).map(mail_id).collect();

    let mut elements: BTreeMap<String, Element> = [
        ("page", page),
        ("header", header()),
        ("content", content),
        ("head", head),
        ("subject", text("/thread/subject", TextSize::Title)),
        ("count", text("/thread/count", TextSize::Note)),
        ("mark_read", mark_button(thread, true)),
        ("mark_unread", mark_button(thread, false)),
        ("mails", mails),
    ]
    .into_iter()
    .map(|(name, element)| (name.to_string(), element))
    .collect();
    elements.extend((0..messages.len()).map(|index| (mail_id(index), mail_element(index))));
    Ok(document("page", state_now, elements))
}

fn mail_state(mail: &Mail, message: &StoredMessage, now: i64) -> Value {
    json!({
        "sender": display_name(&message.header.from),
        "address": message.header.from.address,
        "recipients": recipients(&message.header.to, &message.header.cc),
        "time": time::label(message.date, now, mail.clock.utc_offset),
        "body": text_to_html(&message.text),
    })
}

// ponytail: names every recipient; "to you" needs the account's own address, which
// comes with account linking in milestone 2.
fn recipients(to: &[MailAddress], cc: &[MailAddress]) -> String {
    let names: Vec<String> = to.iter().chain(cc).map(display_name).collect();
    if names.is_empty() { String::new() } else { format!("to {}", names.join(", ")) }
}

/// Marks the thread read or unread, and shows it at once (SPEC 7.4).
fn mark_as(thread: i64, read: bool) -> ActionCall {
    let mut mark = call(MARK_READ, [("thread", json!(thread)), ("read", json!(read))]);
    mark.optimistic = vec![
        json!({"op": "replace", "path": "/thread/unread", "value": !read}),
        json!({"op": "replace", "path": "/thread/read", "value": read}),
    ];
    mark
}

/// One of the two buttons, each shown only while it would change something. Its icon is
/// the thread's current state (the user's choice), its label what pressing it does.
fn mark_button(thread: i64, read: bool) -> Element {
    let (label, icon) = if read { ("Mark as read", "mail-unread") } else { ("Mark as unread", "mail-read") };
    let mut button = element(Component::IconButton(IconButtonProps {
        kind: IconButtonKind::Plain,
        icon: icon.to_string(),
        label: label.to_string(),
        disabled: false.into(),
    }));
    button.visible = Some(state(if read { "/thread/unread" } else { "/thread/read" }));
    button.on.insert("press".into(), mark_as(thread, read));
    button
}

fn header() -> Element {
    element(Component::Header(HeaderProps {
        place: HeaderPlace::Deep,
        trail: vec!["Mail".to_string(), "Inbox".to_string()].into(),
        title: state("/thread/subject"),
        note: None,
    }))
}

fn column(gap: u8) -> Element {
    element(Component::Column(ColumnProps { gap: Some(gap) }))
}

fn text(pointer: &str, size: TextSize) -> Element {
    element(Component::Text(TextProps { text: state(pointer), muted: size == TextSize::Note, size }))
}

fn mail_id(index: usize) -> String {
    format!("mail_{index}")
}

fn mail_element(index: usize) -> Element {
    let field = |name: &str| state(&format!("/thread/messages/{index}/{name}"));
    element(Component::Mail(MailProps {
        sender: field("sender"),
        address: field("address"),
        recipients: field("recipients"),
        time: field("time"),
        body: field("body"),
        own: false.into(),
    }))
}
