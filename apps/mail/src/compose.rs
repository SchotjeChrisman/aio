//! Writing mail: the composer under a thread (a reply), and the compose screen for a new
//! mail, a reply to everyone and a forward (`mail/compose`, `mail/compose/{mode}/{thread}`).
//!
//! Each draft lives in a slot of the screen's state named after how many mails were sent from
//! there. Once one is sent the slot's name moves on, so the screen shows a fresh draft: what
//! the user typed sits in the client's copy of the old slot, which the runner's patch removes.

use std::collections::BTreeMap;

use aio_app::document::{call, document, element, state};
use aio_app::{Error, RouteParams};
use aio_protocol::catalog::{
    ColumnProps, Component, ComposerProps, HeaderPlace, HeaderProps, NoticeProps, NoticeTone,
    OutboxStatusProps, Person, RecipientsFieldProps, ScreenProps, TextFieldProps,
};
use aio_protocol::mail::{DraftAddress, MailDraft};
use aio_protocol::screen::{ActionCall, Bound, Element, ScreenDocument};
use rusqlite::Connection;
use serde_json::{Value, json};

use crate::inbox::display_name;
use crate::send::{self, SEND};
use crate::store::{self, SentMail};
use crate::{Mail, draft, time};

/// The client opens the screen in `params.screen` itself.
const NAVIGATE: &str = "navigate";
const REPLY_ALL: &str = "reply-all";
const FORWARD: &str = "forward";
const CONTENT_GAP: u8 = 14;
const SENDING: &str = "Sending…";
/// The draft fields `mail.send` takes, each read from the slot.
const DRAFT_FIELDS: [&str; 7] = [
    "to",
    "cc",
    "bcc",
    "subject",
    "text",
    "in_reply_to",
    "references",
];

/// The state pointer of the draft slot after `sent` mails.
pub fn slot(sent: i64) -> String {
    format!("/drafts/{sent}")
}

/// The state that holds `draft` in its slot: `{"drafts": {"<sent>": {...}}}`.
pub fn drafts_state(sent: i64, draft: &MailDraft) -> Value {
    let mut fields = serde_json::to_value(draft).expect("a draft serialises");
    fields["sending"] = json!(false);
    fields[send::TYPED] = json!({"to": "", "cc": "", "bcc": ""});
    json!({ sent.to_string(): fields })
}

/// The reply composer under a thread: Send sends the slot's draft, the reply-all and
/// forward tools open the compose screen for the thread.
pub fn reply_composer(slot: &str, placeholder: String, thread: i64) -> Element {
    let mut composer = element(Component::Composer(ComposerProps {
        placeholder: placeholder.into(),
        value: bind(&format!("{slot}/text")),
        send_label: "Send".to_string().into(),
    }));
    // The text goes at once and comes back if the mail is refused or fails (SPEC 7.4).
    let clear_text = json!({"op": "replace", "path": format!("{slot}/text"), "value": ""});
    composer
        .on
        .insert("submit".into(), send_call(slot, vec![clear_text]));
    composer.on.insert(
        "replyAll".into(),
        open(&format!("mail/compose/{REPLY_ALL}/{thread}")),
    );
    composer.on.insert(
        "forward".into(),
        open(&format!("mail/compose/{FORWARD}/{thread}")),
    );
    composer
}

/// "Sending…" while the slot's mail waits for its result.
pub fn sending_status(slot: &str) -> Element {
    let mut status = element(Component::OutboxStatus(OutboxStatusProps {
        text: SENDING.to_string().into(),
        failed: false.into(),
    }));
    status.visible = Some(state(&format!("{slot}/sending")));
    status
}

/// Sends the slot's draft, with what is still typed in its Recipients fields; `optimistic`
/// comes on top of marking it as sending.
fn send_call(slot: &str, mut optimistic: Vec<Value>) -> ActionCall {
    let params = DRAFT_FIELDS
        .into_iter()
        .chain([send::TYPED])
        .map(|field| (field, json!({ "$state": format!("{slot}/{field}") })));
    let mut send_mail = call(SEND, params);
    optimistic.push(json!({"op": "replace", "path": format!("{slot}/sending"), "value": true}));
    send_mail.optimistic = optimistic;
    send_mail.queueable = send::declaration().queueable;
    send_mail
}

fn open(screen: &str) -> ActionCall {
    call(NAVIGATE, [("screen", json!(screen))])
}

/// What the compose screen writes, and where its sent mails count.
enum Mode {
    New,
    ReplyAll(i64),
    Forward(i64),
}

impl Mode {
    fn of(params: &RouteParams) -> Result<Mode, Error> {
        let Some(mode) = params.get("mode") else {
            return Ok(Mode::New);
        };
        let id = params.get("thread").unwrap_or_default();
        let thread: i64 = id
            .parse()
            .map_err(|_| Error::NotFound(format!("thread {id}")))?;
        match mode {
            REPLY_ALL => Ok(Mode::ReplyAll(thread)),
            FORWARD => Ok(Mode::Forward(thread)),
            other => Err(Error::NotFound(format!("compose mode {other}"))),
        }
    }

    fn title(&self) -> &'static str {
        match self {
            Mode::New => "New mail",
            Mode::ReplyAll(_) => "Reply all",
            Mode::Forward(_) => "Forward",
        }
    }

    /// A reply counts in its thread; a new mail and a forward start threads of their own.
    fn counted_in(&self) -> Option<i64> {
        match self {
            Mode::ReplyAll(thread) => Some(*thread),
            Mode::New | Mode::Forward(_) => None,
        }
    }

    fn source_thread(&self) -> Option<i64> {
        match self {
            Mode::New => None,
            Mode::ReplyAll(thread) | Mode::Forward(thread) => Some(*thread),
        }
    }
}

pub fn compose_screen(
    mail: &Mail,
    connection: &Connection,
    params: &RouteParams,
) -> Result<ScreenDocument, Error> {
    let mode = Mode::of(params)?;
    let now = (mail.clock.now)();
    let mut trail = vec!["Mail".to_string(), "Inbox".to_string()];
    let draft = match mode.source_thread() {
        None => draft::new_mail(),
        Some(thread) => {
            let messages = store::thread_messages(connection, thread)?;
            let (Some(first), Some(latest)) = (messages.first(), messages.last()) else {
                return Err(Error::NotFound(format!("thread {thread}")));
            };
            trail.push(first.header.subject.clone());
            match mode {
                Mode::Forward(_) => draft::forward(
                    &latest.header,
                    &latest.text,
                    &time::label(latest.date, now, mail.clock.utc_offset),
                ),
                _ => draft::reply_all(&latest.header, mail.own_address()),
            }
        }
    };
    let (sent, latest_sent) = store::latest_sent(connection, mode.counted_in())?;
    let people: Vec<Person> = store::correspondents(connection, mail.own_address())?
        .iter()
        .map(|address| Person {
            name: display_name(address),
            address: Some(address.address.clone()),
        })
        .collect();
    let slot = slot(sent);

    let mut content = element(Component::Column(ColumnProps {
        gap: Some(CONTENT_GAP),
    }));
    let mut elements: BTreeMap<String, Element> = BTreeMap::new();
    let mut state_now = json!({ "drafts": drafts_state(sent, &draft), "people": people });
    if let Some(latest) = &latest_sent {
        state_now["sent"] = json!(sent_note(mail, latest, now));
        content.children.push("sent".into());
        elements.insert("sent".into(), sent_notice());
    }
    for (name, label) in [("to", "To"), ("cc", "Cc"), ("bcc", "Bcc")] {
        content.children.push(name.into());
        elements.insert(name.into(), recipients_field(&slot, name, label));
    }
    content
        .children
        .extend(["subject".into(), "body".into(), "sending".into()]);
    elements.insert("subject".into(), subject_field(&slot));
    elements.insert("body".into(), body_composer(&slot));
    elements.insert("sending".into(), sending_status(&slot));

    let mut page = element(Component::Screen(ScreenProps {}));
    page.children = vec!["header".into(), "content".into()];
    elements.insert("page".into(), page);
    elements.insert("content".into(), content);
    elements.insert(
        "header".into(),
        element(Component::Header(HeaderProps {
            place: HeaderPlace::Deep,
            trail: trail.into(),
            title: mode.title().to_string().into(),
            note: None,
        })),
    );
    Ok(document("page", state_now, elements))
}

/// "“Re: Plans” went to Ada Lovelace at 10:21."
fn sent_note(mail: &Mail, latest: &SentMail, now: i64) -> String {
    let names: Vec<String> = latest
        .draft
        .to
        .iter()
        .chain(&latest.draft.cc)
        .chain(&latest.draft.bcc)
        .map(name_of)
        .collect();
    let time = time::label(latest.date, now, mail.clock.utc_offset);
    format!(
        "“{}” went to {} at {time}.",
        latest.draft.subject,
        names.join(", ")
    )
}

pub fn name_of(address: &DraftAddress) -> String {
    address
        .name
        .clone()
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| address.address.clone())
}

fn sent_notice() -> Element {
    element(Component::Notice(NoticeProps {
        tone: NoticeTone::Info,
        title: "Sent".to_string().into(),
        text: state("/sent"),
    }))
}

fn recipients_field(slot: &str, name: &str, label: &str) -> Element {
    element(Component::RecipientsField(RecipientsFieldProps {
        label: label.to_string().into(),
        recipients: bind(&format!("{slot}/{name}")),
        value: bind(&format!("{slot}/{}/{name}", send::TYPED)),
        suggestions: state("/people"),
    }))
}

fn subject_field(slot: &str) -> Element {
    element(Component::TextField(TextFieldProps {
        label: "Subject".to_string().into(),
        value: bind(&format!("{slot}/subject")),
        placeholder: None,
        help: None,
        error: None,
        disabled: false.into(),
        secret: None,
    }))
}

/// The mail's text with Send; the reply and forward tools belong to a thread's composer, so
/// they have nothing to do here and draw inert.
fn body_composer(slot: &str) -> Element {
    let mut composer = element(Component::Composer(ComposerProps {
        placeholder: "Write your mail".to_string().into(),
        value: bind(&format!("{slot}/text")),
        send_label: "Send".to_string().into(),
    }));
    composer
        .on
        .insert("submit".into(), send_call(slot, Vec::new()));
    composer
}

fn bind<T>(pointer: &str) -> Bound<T> {
    Bound::BindState {
        bind_state: pointer.to_string(),
    }
}
