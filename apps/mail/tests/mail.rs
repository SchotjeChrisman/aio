//! The Mail app on the test kit, with a scripted mail connector.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

use aio_app::test_kit::{Script, TestKit};
use aio_app::{DATABASE_FILE, Error, TempDataDir};
use aio_protocol::catalog::Component;
use aio_protocol::envelope::{EnvelopeError, ErrorCode};
use aio_protocol::link::ActionStatus;
use aio_protocol::mail::{self, ChangeResult, MailAddress, MailHeader, MailMessage, SyncChanges};
use aio_protocol::process::{ActionOutcome, ActionRequest, Clash, Effect, ScreenUpdate};
use aio_protocol::screen::ScreenDocument;
use app_mail::{Clock, Config, MARK_READ, app};
use serde_json::{Value, json};

const CONNECTOR: &str = "conn-proton";
const ACCOUNT: &str = "fixture";
/// Monday 2026-12-14 12:00 UTC; the screens show times at +01:00.
const NOW: i64 = 1_797_249_600;
const INBOX: &str = "mail/inbox";
const DINNER: &str = "mail/thread/1";
const OFFICE: &str = "mail/thread/3";

/// The connector's side: queued sync answers, messages by id, queued flag answers.
#[derive(Default)]
struct Mailbox {
    syncs: VecDeque<SyncChanges>,
    messages: HashMap<String, MailMessage>,
    flags: VecDeque<Result<ActionStatus, EnvelopeError>>,
}

impl Mailbox {
    fn with_first_sync(messages: Vec<MailMessage>) -> Self {
        let mut mailbox = Mailbox::default();
        mailbox.queue_sync(messages.iter().map(|message| message.header.clone()).collect(), &[], false, "c1");
        mailbox.add(messages);
        mailbox
    }

    fn add(&mut self, messages: Vec<MailMessage>) {
        for message in messages {
            self.messages.insert(message.header.id.clone(), message);
        }
    }

    fn queue_sync(&mut self, changed: Vec<MailHeader>, removed: &[&str], reset: bool, cursor: &str) {
        let removed = removed.iter().map(|id| id.to_string()).collect();
        self.syncs.push_back(SyncChanges { changed, removed, reset, cursor: cursor.into() });
    }

    fn answer(&mut self, message: &str, body: Value) -> Result<Value, EnvelopeError> {
        match message {
            mail::SYNC => {
                let nothing_new = SyncChanges { changed: vec![], removed: vec![], reset: false, cursor: "same".into() };
                Ok(json!(self.syncs.pop_front().unwrap_or(nothing_new)))
            }
            mail::MESSAGE => {
                let id = body["id"].as_str().unwrap_or_default();
                let message = self.messages.get(id).ok_or_else(|| EnvelopeError::new(ErrorCode::NotFound, "no such message"))?;
                Ok(json!(message))
            }
            mail::FLAG => {
                let status = self.flags.pop_front().unwrap_or(Ok(ActionStatus::Done))?;
                Ok(json!(ChangeResult { status }))
            }
            other => Err(EnvelopeError::new(ErrorCode::NotFound, format!("unscripted {other}"))),
        }
    }
}

fn script(mailbox: Arc<Mutex<Mailbox>>) -> Script {
    Box::new(move |message, body| mailbox.lock().unwrap().answer(message, body))
}

fn person(name: Option<&str>, address: &str) -> MailAddress {
    MailAddress { name: name.map(Into::into), address: address.into() }
}

struct Draft {
    id: &'static str,
    message_id: &'static str,
    references: &'static [&'static str],
    from: MailAddress,
    subject: &'static str,
    date: &'static str,
    seen: bool,
    text: &'static str,
}

fn message(draft: Draft) -> MailMessage {
    MailMessage {
        header: MailHeader {
            id: draft.id.into(),
            folder: "INBOX".into(),
            message_id: Some(draft.message_id.into()),
            in_reply_to: draft.references.last().map(|reference| reference.to_string()),
            references: draft.references.iter().map(|reference| reference.to_string()).collect(),
            from: draft.from,
            to: vec![person(Some("Sam Reed"), "sam@example.org")],
            cc: vec![person(None, "jo@example.org")],
            subject: draft.subject.into(),
            date: draft.date.into(),
            seen: draft.seen,
        },
        text: draft.text.into(),
        html: None,
    }
}

/// Three threads: a dinner of two mails (the reply unread), a library notice (unread)
/// and last week's statement (read).
fn fixture() -> Vec<MailMessage> {
    vec![
        message(Draft {
            id: "1",
            message_id: "dinner@example.org",
            references: &[],
            from: person(Some("Mara Lind"), "mara@example.org"),
            subject: "Dinner on Friday?",
            date: "2026-12-14T08:41:00Z",
            seen: true,
            text: "Hi, shall we have dinner on Friday?\nI found a place near the harbour.",
        }),
        message(Draft {
            id: "2",
            message_id: "reply@example.org",
            references: &["dinner@example.org"],
            from: person(Some("Tom Becker"), "tom@example.org"),
            subject: "Re: Dinner on Friday?",
            date: "2026-12-14T08:58:00Z",
            seen: false,
            text: "I am in. Can we make it 20:00? <my train> gets in at 19:40.",
        }),
        message(Draft {
            id: "3",
            message_id: "loan@example.org",
            references: &[],
            from: person(Some("City Library"), "library@example.org"),
            subject: "Your loan ends in three days",
            date: "2026-12-14T07:12:00Z",
            seen: false,
            text: "Renew it online or at the desk.",
        }),
        message(Draft {
            id: "4",
            message_id: "statement@example.org",
            references: &[],
            from: person(None, "office@example.org"),
            subject: "Annual statement",
            date: "2026-12-07T10:00:00+01:00",
            seen: true,
            text: "Your annual statement is ready.",
        }),
    ]
}

fn header_of(id: &str) -> MailHeader {
    fixture().into_iter().find(|message| message.header.id == id).unwrap().header
}

fn mail_app() -> aio_app::App {
    let config = Config { connector: CONNECTOR.into(), account: ACCOUNT.into() };
    app(config, Clock { utc_offset: 3600, now: || NOW })
}

async fn start(mailbox: Mailbox) -> (TestKit, Arc<Mutex<Mailbox>>) {
    let mailbox = Arc::new(Mutex::new(mailbox));
    let mut kit = TestKit::start(mail_app(), TempDataDir::new(), vec![(CONNECTOR, script(mailbox.clone()))])
        .await
        .unwrap();
    kit.settle().await;
    (kit, mailbox)
}

async fn open(kit: &mut TestKit, screen: &str) -> ScreenDocument {
    kit.open(screen).await.answer.unwrap()
}

fn mark(id: &str, thread: i64, read: bool) -> ActionRequest {
    ActionRequest {
        id: id.into(),
        action: MARK_READ.into(),
        params: [("thread".to_string(), json!(thread)), ("read".to_string(), json!(read))].into(),
        base: None,
    }
}

fn update_of<'a>(updates: &'a [ScreenUpdate], screen: &str) -> &'a ScreenDocument {
    &updates.iter().find(|update| update.screen == screen).unwrap_or_else(|| panic!("no update of {screen}")).document
}

fn inbox_rows(document: &ScreenDocument) -> Vec<(String, bool)> {
    let threads = document.state["threads"].as_array().unwrap();
    threads
        .iter()
        .map(|thread| (thread["subject"].as_str().unwrap().to_string(), thread["unread"].as_bool().unwrap()))
        .collect()
}

fn calls_of(kit: &TestKit, message: &str) -> Vec<Value> {
    kit.take_calls().into_iter().filter(|call| call.message == message).map(|call| call.body).collect()
}

fn count(kit: &TestKit, sql: &str) -> i64 {
    let connection = rusqlite::Connection::open(kit.data_dir().join(DATABASE_FILE)).unwrap();
    connection.query_row(sql, [], |row| row.get(0)).unwrap()
}

#[tokio::test]
async fn registers_mail_with_its_glyph_start_and_action() {
    let (kit, _) = start(Mailbox::default()).await;

    let registration = kit.registration().app.clone().unwrap();
    assert_eq!((registration.title.as_str(), registration.glyph.as_str()), ("Mail", "Mail"));
    assert_eq!(registration.start, INBOX);
    let action = &registration.actions[0];
    assert_eq!(action.name, MARK_READ);
    assert_eq!((action.effect, action.queueable, action.clash), (Effect::Change, true, Clash::SkipIfGone));
}

#[tokio::test]
async fn an_empty_inbox_shows_the_empty_state() {
    let (mut kit, _) = start(Mailbox::default()).await;

    insta::assert_json_snapshot!("inbox_empty", open(&mut kit, INBOX).await);
}

#[tokio::test]
async fn the_inbox_lists_threads_newest_first() {
    let (mut kit, _) = start(Mailbox::with_first_sync(fixture())).await;

    insta::assert_json_snapshot!("inbox", open(&mut kit, INBOX).await);
}

#[tokio::test]
async fn an_unread_thread_marks_itself_read_when_shown() {
    let (mut kit, _) = start(Mailbox::with_first_sync(fixture())).await;

    insta::assert_json_snapshot!("thread_unread", open(&mut kit, DINNER).await);
}

#[tokio::test]
async fn a_read_thread_offers_mark_as_unread() {
    let (mut kit, _) = start(Mailbox::with_first_sync(fixture())).await;

    insta::assert_json_snapshot!("thread_read", open(&mut kit, OFFICE).await);
}

#[tokio::test]
async fn a_thread_that_does_not_exist_is_not_found() {
    let (mut kit, _) = start(Mailbox::with_first_sync(fixture())).await;

    for screen in ["mail/thread/99", "mail/thread/abc"] {
        let missing = kit.open(screen).await.answer.unwrap_err();
        assert_eq!(missing.code, ErrorCode::NotFound, "{screen}");
    }
}

#[tokio::test]
async fn the_first_sync_fetches_every_message_and_the_next_uses_its_cursor() {
    let (mut kit, _) = start(Mailbox::with_first_sync(fixture())).await;

    let calls = kit.take_calls();
    assert_eq!(calls[0].message, mail::SYNC);
    assert_eq!(calls[0].body, json!({"account": ACCOUNT, "folder": "INBOX"}));
    let fetched: Vec<&str> = calls[1..].iter().map(|call| call.body["id"].as_str().unwrap()).collect();
    assert_eq!(fetched, ["1", "2", "3", "4"]);

    kit.event(CONNECTOR, mail::CHANGED, json!({"account": ACCOUNT, "folder": "INBOX"})).await;

    assert_eq!(calls_of(&kit, mail::SYNC), [json!({"account": ACCOUNT, "folder": "INBOX", "cursor": "c1"})]);
}

#[tokio::test]
async fn an_incremental_sync_adds_new_mail_updates_flags_and_hides_removed_mail() {
    let mut first = fixture();
    first.truncate(1);
    let (mut kit, mailbox) = start(Mailbox::with_first_sync(first)).await;
    open(&mut kit, INBOX).await;
    let mut unread_again = header_of("1");
    unread_again.seen = false;
    {
        let mut mailbox = mailbox.lock().unwrap();
        mailbox.add(fixture());
        mailbox.queue_sync(vec![unread_again, header_of("3")], &[], false, "c2");
        mailbox.queue_sync(vec![], &["3"], false, "c3");
    }
    kit.take_calls();

    let updates = kit.event(CONNECTOR, mail::CHANGED, json!({"account": ACCOUNT, "folder": "INBOX"})).await;

    let fetched: Vec<Value> = calls_of(&kit, mail::MESSAGE);
    assert_eq!(fetched, [json!({"account": ACCOUNT, "id": "3"})]);
    assert_eq!(
        inbox_rows(update_of(&updates, INBOX)),
        [("Dinner on Friday?".to_string(), true), ("Your loan ends in three days".to_string(), true)]
    );

    let updates = kit.event(CONNECTOR, mail::CHANGED, json!({"account": ACCOUNT, "folder": "INBOX"})).await;

    assert_eq!(calls_of(&kit, mail::SYNC)[0]["cursor"], "c2");
    assert_eq!(inbox_rows(update_of(&updates, INBOX)), [("Dinner on Friday?".to_string(), true)]);
    assert_eq!(count(&kit, "SELECT count(*) FROM messages WHERE removed = 1"), 1);
    assert_eq!(count(&kit, "SELECT cursor = 'c3' FROM cursors"), 1);
}

#[tokio::test]
async fn a_reset_replaces_the_inbox_and_keeps_the_old_rows() {
    let (mut kit, mailbox) = start(Mailbox::with_first_sync(fixture())).await;
    open(&mut kit, INBOX).await;
    let mut dinner = fixture().remove(0);
    dinner.header.id = "1".into();
    let mut loan = fixture().remove(2);
    loan.header.id = "2".into();
    {
        let mut mailbox = mailbox.lock().unwrap();
        mailbox.messages.clear();
        mailbox.queue_sync(vec![dinner.header.clone(), loan.header.clone()], &[], true, "r1");
        mailbox.add(vec![dinner, loan]);
    }
    kit.take_calls();

    let updates = kit.event(CONNECTOR, mail::CHANGED, json!({"account": ACCOUNT, "folder": "INBOX"})).await;

    assert_eq!(calls_of(&kit, mail::MESSAGE).len(), 2, "a reset fetches every message again");
    assert_eq!(
        inbox_rows(update_of(&updates, INBOX)),
        [("Dinner on Friday?".to_string(), false), ("Your loan ends in three days".to_string(), true)]
    );
    assert_eq!(count(&kit, "SELECT count(*) FROM messages"), 6);
    assert_eq!(count(&kit, "SELECT count(*) FROM messages WHERE removed = 0"), 2);
}

#[tokio::test]
async fn the_first_sync_is_retried_until_the_connector_answers() {
    let mailbox = Mutex::new(Mailbox::with_first_sync(fixture()));
    let mut down = true;
    let starting: Script = Box::new(move |message, body| {
        if std::mem::replace(&mut down, false) {
            return Err(EnvelopeError::new(ErrorCode::Unavailable, "conn-proton is not running"));
        }
        mailbox.lock().unwrap().answer(message, body)
    });
    let mut kit = TestKit::start(mail_app(), TempDataDir::new(), vec![(CONNECTOR, starting)]).await.unwrap();

    kit.settle().await;

    assert_eq!(calls_of(&kit, mail::SYNC).len(), 2);
    assert_eq!(inbox_rows(&open(&mut kit, INBOX).await).len(), 3);
}

#[tokio::test]
async fn a_change_of_another_account_or_folder_is_ignored() {
    let (mut kit, _) = start(Mailbox::with_first_sync(fixture())).await;
    kit.take_calls();

    kit.event(CONNECTOR, mail::CHANGED, json!({"account": "other", "folder": "INBOX"})).await;
    kit.event(CONNECTOR, mail::CHANGED, json!({"account": ACCOUNT, "folder": "Archive"})).await;

    assert!(kit.take_calls().is_empty());
}

#[tokio::test]
async fn mark_read_flags_the_unread_mail_and_sends_open_screens_before_answering() {
    let (mut kit, _) = start(Mailbox::with_first_sync(fixture())).await;
    open(&mut kit, INBOX).await;
    open(&mut kit, DINNER).await;
    kit.take_calls();

    let answered = kit.action(mark("action-1", 1, true)).await;

    assert_eq!(answered.answer.unwrap(), ActionOutcome { status: ActionStatus::Done, reason: None });
    assert_eq!(
        calls_of(&kit, mail::FLAG),
        [json!({"account": ACCOUNT, "action": "action-1:2", "id": "2", "seen": true})]
    );
    assert_eq!(inbox_rows(update_of(&answered.updates, INBOX))[0], ("Dinner on Friday?".to_string(), false));
    let thread = update_of(&answered.updates, DINNER);
    assert_eq!(thread.state["thread"]["unread"], false);
    assert!(thread.elements["page"].on.is_empty(), "a read thread does not mark itself read again");
}

#[tokio::test]
async fn mark_unread_flags_every_read_mail_of_the_thread() {
    let (mut kit, _) = start(Mailbox::with_first_sync(fixture())).await;
    open(&mut kit, OFFICE).await;
    kit.take_calls();

    let answered = kit.action(mark("action-2", 3, false)).await;

    assert_eq!(answered.answer.unwrap().status, ActionStatus::Done);
    assert_eq!(
        calls_of(&kit, mail::FLAG),
        [json!({"account": ACCOUNT, "action": "action-2:4", "id": "4", "seen": false})]
    );
    assert_eq!(update_of(&answered.updates, OFFICE).state["thread"]["read"], false);
}

#[tokio::test]
async fn marking_a_thread_that_is_gone_is_done() {
    let (mut kit, _) = start(Mailbox::with_first_sync(fixture())).await;
    open(&mut kit, INBOX).await;
    kit.take_calls();

    let answered = kit.action(mark("action-3", 99, true)).await;

    assert_eq!(answered.answer.unwrap().status, ActionStatus::Done);
    assert!(kit.take_calls().is_empty());
    assert!(answered.updates.is_empty());
}

#[tokio::test]
async fn a_connector_error_fails_the_action_and_changes_nothing() {
    let (mut kit, mailbox) = start(Mailbox::with_first_sync(fixture())).await;
    open(&mut kit, DINNER).await;
    mailbox.lock().unwrap().flags.push_back(Err(EnvelopeError::new(ErrorCode::Unavailable, "Bridge is down")));

    let answered = kit.action(mark("action-4", 1, true)).await;

    let outcome = answered.answer.unwrap();
    assert_eq!(outcome.status, ActionStatus::Failed);
    assert_eq!(outcome.reason.as_deref(), Some("Bridge is down"));
    assert!(answered.updates.is_empty());
    assert_eq!(count(&kit, "SELECT count(*) FROM messages WHERE seen = 0"), 2);
}

#[tokio::test]
async fn an_unknown_flag_makes_the_action_unknown_and_keeps_what_was_done() {
    let mut messages = fixture();
    messages[0].header.seen = false;
    let (mut kit, mailbox) = start(Mailbox::with_first_sync(messages)).await;
    open(&mut kit, DINNER).await;
    mailbox.lock().unwrap().flags.extend([Ok(ActionStatus::Done), Ok(ActionStatus::Unknown)]);

    let answered = kit.action(mark("action-5", 1, true)).await;

    assert_eq!(answered.answer.unwrap().status, ActionStatus::Unknown);
    assert_eq!(count(&kit, "SELECT seen FROM messages WHERE remote_id = '1'"), 1);
    assert_eq!(count(&kit, "SELECT seen FROM messages WHERE remote_id = '2'"), 0);
    assert_eq!(update_of(&answered.updates, DINNER).state["thread"]["unread"], true);
}

#[tokio::test]
async fn mark_read_with_bad_params_is_refused() {
    let (mut kit, _) = start(Mailbox::with_first_sync(fixture())).await;
    let mut action = mark("action-6", 1, true);
    action.params.insert("thread".into(), json!("one"));

    let answered = kit.action(action).await;

    assert_eq!(answered.answer.unwrap().status, ActionStatus::Refused);
}

#[tokio::test]
async fn the_unread_screen_runs_mark_read_with_an_instant_result() {
    let (mut kit, _) = start(Mailbox::with_first_sync(fixture())).await;

    let thread = open(&mut kit, DINNER).await;

    let on_open = &thread.elements["page"].on["open"];
    assert_eq!(on_open.action, MARK_READ);
    assert_eq!(on_open.params["read"], true);
    assert_eq!(on_open.optimistic.len(), 2);
    assert!(matches!(thread.elements["mail_0"].component, Component::Mail(_)));
}

#[tokio::test]
async fn refuses_to_start_on_a_newer_schema() {
    let data = TempDataDir::new();
    let connection = rusqlite::Connection::open(data.path().join(DATABASE_FILE)).unwrap();
    connection.pragma_update(None, "user_version", 2).unwrap();
    drop(connection);

    let refused = TestKit::start(mail_app(), data, Vec::new()).await;

    assert!(matches!(refused, Err(Error::NewerSchema { found: 2, known: 1 })));
}
