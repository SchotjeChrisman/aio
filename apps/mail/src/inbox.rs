//! `mail/inbox`: one Mail row per thread, newest first.

use std::collections::BTreeMap;

use aio_app::document::{call, document, element, item, state};
use aio_app::{Error, RouteParams};
use aio_protocol::catalog::{
    Component, EmptyStateProps, HeaderPlace, HeaderProps, ListProps, MailRowProps, ScreenProps,
};
use aio_protocol::mail::MailAddress;
use aio_protocol::screen::{Element, ScreenDocument};
use rusqlite::Connection;
use serde_json::json;

use crate::store::{self, ThreadSummary};
use crate::{Mail, time};

/// The client opens the screen in `params.screen` itself.
const NAVIGATE: &str = "navigate";

pub fn inbox_screen(mail: &Mail, connection: &Connection, _: &RouteParams) -> Result<ScreenDocument, Error> {
    let threads = store::inbox_threads(connection)?;
    let now = (mail.clock.now)();
    let unread = threads.iter().filter(|thread| thread.unread).count();
    let rows: Vec<_> = threads.iter().map(|thread| row(mail, thread, now)).collect();

    let mut elements = BTreeMap::new();
    let mut page = element(Component::Screen(ScreenProps {}));
    page.children = vec!["header".into()];
    elements.insert("header".to_string(), header(unread));
    if rows.is_empty() {
        page.children.push("empty".into());
        elements.insert("empty".into(), empty_inbox());
    } else {
        page.children.push("threads".into());
        elements.insert("threads".into(), element(Component::List(ListProps {
            items: state("/threads"),
            template: "thread".into(),
        })));
        elements.insert("thread".into(), thread_row());
    }
    elements.insert("page".into(), page);
    Ok(document("page", json!({ "threads": rows }), elements))
}

pub fn display_name(address: &MailAddress) -> String {
    address.name.clone().filter(|name| !name.trim().is_empty()).unwrap_or_else(|| address.address.clone())
}

fn row(mail: &Mail, thread: &ThreadSummary, now: i64) -> serde_json::Value {
    json!({
        "sender": display_name(&thread.latest.from),
        "subject": thread.first.subject,
        "time": time::label(thread.latest_date, now, mail.clock.utc_offset),
        "unread": thread.unread,
        "screen": format!("mail/thread/{}", thread.id),
    })
}

fn header(unread: usize) -> Element {
    element(Component::Header(HeaderProps {
        place: HeaderPlace::App,
        trail: vec!["Mail".to_string()].into(),
        title: "Inbox".to_string().into(),
        note: (unread > 0).then(|| format!("{unread} unread").into()),
    }))
}

fn thread_row() -> Element {
    let mut row = element(Component::MailRow(MailRowProps {
        sender: item("/sender"),
        subject: item("/subject"),
        time: item("/time"),
        unread: item("/unread"),
        selected: false.into(),
    }));
    row.on.insert("press".into(), call(NAVIGATE, [("screen", json!({ "$item": "/screen" }))]));
    row
}

fn empty_inbox() -> Element {
    element(Component::EmptyState(EmptyStateProps {
        title: "No mail".to_string().into(),
        text: "New mail shows up here.".to_string().into(),
    }))
}
