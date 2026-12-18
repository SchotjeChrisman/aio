//! `mail/thread/<id>`: a thread's mails, oldest first, with marking it read or unread.

use std::collections::BTreeMap;

use aio_app::document::{call, document, element, item, state};
use aio_app::{Error, RouteParams};
use aio_protocol::catalog::{
    ButtonKind, ButtonProps, Component, HeaderPlace, HeaderProps, ListProps, MailProps, RowProps, ScreenProps,
    TextProps,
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
    page.children = vec!["header".into(), "summary".into(), "mails".into()];
    if unread {
        page.on.insert("open".into(), mark_as(thread, true));
    }
    let mut summary = element(Component::Row(RowProps { gap: None }));
    summary.children = vec!["subject".into(), "count".into(), "mark_read".into(), "mark_unread".into()];

    let elements: BTreeMap<String, Element> = [
        ("page", page),
        ("header", header()),
        ("summary", summary),
        ("subject", text("/thread/subject", false)),
        ("count", text("/thread/count", true)),
        ("mark_read", mark_button(thread, true)),
        ("mark_unread", mark_button(thread, false)),
        ("mails", element(Component::List(ListProps { items: state("/thread/messages"), template: "mail".into() }))),
        ("mail", mail_element()),
    ]
    .into_iter()
    .map(|(name, element)| (name.to_string(), element))
    .collect();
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

/// One of the two buttons, each shown only while it would change something.
fn mark_button(thread: i64, read: bool) -> Element {
    let label = if read { "Mark as read" } else { "Mark as unread" };
    let mut button = element(Component::Button(ButtonProps {
        kind: ButtonKind::Quiet,
        label: label.to_string().into(),
        icon: None,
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

fn text(pointer: &str, muted: bool) -> Element {
    element(Component::Text(TextProps { text: state(pointer), muted }))
}

fn mail_element() -> Element {
    element(Component::Mail(MailProps {
        sender: item("/sender"),
        address: item("/address"),
        recipients: item("/recipients"),
        time: item("/time"),
        body: item("/body"),
        own: false.into(),
    }))
}
