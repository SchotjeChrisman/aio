//! The Mail app on the test kit, with a scripted mail connector.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::sync::{Arc, Mutex};

use aio_app::test_kit::{Script, TestKit};
use aio_app::{DATABASE_FILE, Error, TempDataDir};
use aio_protocol::catalog::Component;
use aio_protocol::envelope::{EnvelopeError, ErrorCode};
use aio_protocol::link::ActionStatus;
use aio_protocol::mail::{self, ChangeResult, MailAddress, MailHeader, MailMessage, SyncChanges};
use aio_protocol::process::{ActionOutcome, ActionRequest, Clash, Effect, ScreenUpdate};
use aio_protocol::screen::ScreenDocument;
use aio_protocol::connector::{LINK, NEEDS_USER};
use app_mail::{Clock, Config, DESCRIBE_SEND, MARK_READ, SEND, SIGN_IN, app};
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
    /// Sync answers for the Sent folder; INBOX takes `syncs`.
    sent_syncs: VecDeque<SyncChanges>,
    sends: VecDeque<Result<ChangeResult, EnvelopeError>>,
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
                let queue = if body["folder"] == "Sent" { &mut self.sent_syncs } else { &mut self.syncs };
                Ok(json!(queue.pop_front().unwrap_or(nothing_new)))
            }
            mail::SEND => Ok(json!(self.sends.pop_front().unwrap_or(Ok(ChangeResult::of(ActionStatus::Done)))?)),
            mail::MESSAGE => {
                let id = body["id"].as_str().unwrap_or_default();
                let message = self.messages.get(id).ok_or_else(|| EnvelopeError::new(ErrorCode::NotFound, "no such message"))?;
                Ok(json!(message))
            }
            mail::FLAG => {
                let status = self.flags.pop_front().unwrap_or(Ok(ActionStatus::Done))?;
                Ok(json!(ChangeResult::of(status)))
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
    let config = Config { connector: CONNECTOR.into(), account: ACCOUNT.into(), address: None, sent_folder: "Sent".into() };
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
    let declared = |name: &str| registration.actions.iter().find(|action| action.name == name).unwrap().clone();
    let mark = declared(MARK_READ);
    assert_eq!((mark.effect, mark.queueable, mark.clash), (Effect::Change, true, Clash::SkipIfGone));
    let send = declared(SEND);
    assert_eq!((send.effect, send.queueable, send.clash, send.timeout), (Effect::Change, true, Clash::Apply, 60));
    assert_eq!(send.describe.as_deref(), Some(DESCRIBE_SEND));
    assert_eq!(send.params["title"], "MailDraft");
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
    connection.pragma_update(None, "user_version", 4).unwrap();
    drop(connection);

    let refused = TestKit::start(mail_app(), data, Vec::new()).await;

    assert!(matches!(refused, Err(Error::NewerSchema { found: 4, known: 3 })));
}

fn login_step(problem: Option<&str>) -> Value {
    json!({
        "account": ACCOUNT,
        "step": {"kind": "login", "fields": [
            {"name": "username", "label": "Proton user name"},
            {"name": "password", "label": "Password", "secret": true}
        ]},
        "problem": problem
    })
}

fn sign_in(id: &str, answers: Value) -> ActionRequest {
    ActionRequest {
        id: id.into(),
        action: SIGN_IN.into(),
        params: [("answers".to_string(), answers)].into(),
        base: None,
    }
}

#[tokio::test]
async fn a_needs_user_step_takes_the_place_of_the_inbox_until_it_is_answered() {
    let (mut kit, mailbox) = start(Mailbox::with_first_sync(fixture())).await;
    open(&mut kit, INBOX).await;

    let updates = kit.event(CONNECTOR, NEEDS_USER, login_step(None)).await;
    let form = update_of(&updates, INBOX);
    let Component::TextField(password) = &form.elements["field_password"].component else { panic!("{form:?}") };
    assert_eq!(password.secret, Some(true));
    assert_eq!(form.elements["submit"].on["press"].action, SIGN_IN);

    // The connector answers the password with the code step, then the code with none.
    let links = Arc::new(Mutex::new(VecDeque::from([
        json!({"next": {"account": ACCOUNT, "step": {"kind": "code", "label": "Two-factor code"}}}),
        json!({}),
    ])));
    let (answers_seen, mail_answers) = (Arc::new(Mutex::new(Vec::new())), mailbox.clone());
    let (links_left, seen) = (links.clone(), answers_seen.clone());
    kit.script(CONNECTOR, Box::new(move |message, body| {
        if message == LINK {
            seen.lock().unwrap().push(body);
            return Ok(links_left.lock().unwrap().pop_front().unwrap());
        }
        mail_answers.lock().unwrap().answer(message, body)
    }));

    let answered = kit.action(sign_in("sign-1", json!({"username": "someone", "password": "pw"}))).await;
    assert_eq!(answered.answer.unwrap().status, ActionStatus::Done);
    let code = update_of(&answered.updates, INBOX);
    assert!(code.elements.contains_key("field_code"), "{code:?}");
    assert_eq!(code.state, json!({"answers": {"code": ""}}));

    let answered = kit.action(sign_in("sign-2", json!({"code": "123456"}))).await;
    assert_eq!(answered.answer.unwrap().status, ActionStatus::Done);
    let inbox = update_of(&answered.updates, INBOX);
    assert!(inbox.elements.contains_key("threads"), "{inbox:?}");
    let seen = answers_seen.lock().unwrap();
    assert_eq!(seen[0], json!({"account": ACCOUNT, "answers": {"username": "someone", "password": "pw"}}));
    assert_eq!(seen[1]["answers"], json!({"code": "123456"}));
}

#[tokio::test]
async fn a_step_for_another_account_is_ignored_and_a_failed_link_keeps_the_step() {
    let (mut kit, _) = start(Mailbox::with_first_sync(fixture())).await;
    let mut other = login_step(None);
    other["account"] = json!("other");
    kit.event(CONNECTOR, NEEDS_USER, other).await;
    assert!(open(&mut kit, INBOX).await.elements.contains_key("threads"));

    kit.event(CONNECTOR, NEEDS_USER, login_step(Some("Wrong user name or password."))).await;
    kit.script(CONNECTOR, Box::new(|_, _| Err(EnvelopeError::new(ErrorCode::Unavailable, "bridge: connecting"))));
    let answered = kit.action(sign_in("sign-3", json!({"username": "someone", "password": "pw"}))).await;
    let outcome = answered.answer.unwrap();
    assert_eq!((outcome.status, outcome.reason.as_deref()), (ActionStatus::Failed, Some("bridge: connecting")));
    let still = open(&mut kit, INBOX).await;
    assert!(still.elements.contains_key("problem") && still.elements.contains_key("field_password"));
}

// Sending (mail.send, the composer and the compose screen).

/// The draft the dinner thread's composer holds, with `text` typed: params as the client
/// sends them, read from the screen's draft slot.
fn reply_params(thread: &ScreenDocument, text: &str) -> BTreeMap<String, Value> {
    submit_params(thread, "composer", &[("text", json!(text))])
}

/// The params `element`'s Send gives once `edits` (a field of the draft slot, its value) are typed.
fn submit_params(screen: &ScreenDocument, element: &str, edits: &[(&str, Value)]) -> BTreeMap<String, Value> {
    let submit = &screen.elements[element].on["submit"];
    assert_eq!(submit.action, SEND);
    let mut state = screen.state.clone();
    let slot = submit.params["text"]["$state"].as_str().unwrap().trim_end_matches("/text").to_string();
    for (field, value) in edits {
        *state.pointer_mut(&format!("{slot}/{field}")).unwrap() = value.clone();
    }
    submit
        .params
        .iter()
        .map(|(name, pointer)| (name.clone(), state.pointer(pointer["$state"].as_str().unwrap()).unwrap().clone()))
        .collect()
}

fn send_action(id: &str, params: BTreeMap<String, Value>) -> ActionRequest {
    ActionRequest { id: id.into(), action: SEND.into(), params, base: None }
}

#[tokio::test]
async fn the_thread_composer_replies_to_the_latest_sender_in_the_thread() {
    let (mut kit, _) = start(Mailbox::with_first_sync(fixture())).await;
    let thread = open(&mut kit, DINNER).await;

    let submit = &thread.elements["composer"].on["submit"];
    assert!(submit.queueable, "a send may wait in the outbox");
    assert_eq!(submit.optimistic.len(), 2, "the text goes and Sending shows at once");
    let params = reply_params(&thread, "20:00 is fine.");
    assert_eq!(params["to"], json!([{"name": "Tom Becker", "address": "tom@example.org"}]));
    assert_eq!(params["subject"], "Re: Dinner on Friday?");
    assert_eq!(params["in_reply_to"], "reply@example.org");
    assert_eq!(params["references"], json!(["dinner@example.org", "reply@example.org"]));
    assert_eq!(thread.elements["composer"].on["replyAll"].params["screen"], "mail/compose/reply-all/1");
    assert_eq!(thread.elements["composer"].on["forward"].params["screen"], "mail/compose/forward/1");
}

#[tokio::test]
async fn a_sent_reply_shows_as_the_users_own_until_its_sent_copy_syncs() {
    let (mut kit, mailbox) = start(Mailbox::with_first_sync(fixture())).await;
    let thread = open(&mut kit, DINNER).await;
    kit.take_calls();

    let answered = kit.action(send_action("send-1", reply_params(&thread, "20:00 is fine."))).await;

    assert_eq!(answered.answer.unwrap(), ActionOutcome { status: ActionStatus::Done, reason: None });
    let sent = calls_of(&kit, mail::SEND);
    assert_eq!(sent.len(), 1);
    assert_eq!((sent[0]["account"].as_str(), sent[0]["action"].as_str()), (Some(ACCOUNT), Some("send-1")));
    assert_eq!(sent[0]["message_id"], "send-1@aio.invalid");
    assert_eq!(sent[0]["draft"]["text"], "20:00 is fine.");
    let updated = update_of(&answered.updates, DINNER);
    let mails = updated.state["thread"]["messages"].as_array().unwrap();
    assert_eq!(mails.len(), 3);
    assert_eq!((mails[2]["sender"].as_str(), mails[2]["own"].as_bool()), (Some("You"), Some(true)));
    assert_eq!(updated.state["thread"]["count"], "3 mails");
    assert!(updated.state["drafts"]["1"]["text"] == "", "a fresh draft after sending");
    assert!(updated.state["drafts"].get("0").is_none(), "the sent draft's slot is gone");

    // The Sent folder brings the server's copy: shown once, as the user's own.
    let mut copy = message(Draft {
        id: "9",
        message_id: "send-1@aio.invalid",
        references: &["dinner@example.org", "reply@example.org"],
        from: person(None, ACCOUNT),
        subject: "Re: Dinner on Friday?",
        date: "2026-12-14T11:30:00Z",
        seen: true,
        text: "20:00 is fine.",
    });
    copy.header.folder = "Sent".into();
    mailbox.lock().unwrap().add(vec![copy.clone()]);
    mailbox.lock().unwrap().sent_syncs.push_back(SyncChanges {
        changed: vec![copy.header],
        removed: vec![],
        reset: false,
        cursor: "s1".into(),
    });
    let answered = kit.action(send_action("send-2", reply_params(updated, "And bring the map."))).await;
    let last = answered.updates.iter().rev().find(|update| update.screen == DINNER).expect("an update of the thread");
    let mails = last.document.state["thread"]["messages"].as_array().unwrap().clone();
    let senders: Vec<&str> = mails.iter().map(|mail| mail["sender"].as_str().unwrap()).collect();
    assert_eq!(senders, ["Mara Lind", "Tom Becker", "You", "You"], "the synced copy stands in for send-1");
    assert_eq!(mails[2]["own"], true);

    let inbox = open(&mut kit, INBOX).await;
    let dinner = inbox.state["threads"].as_array().unwrap().iter().find(|row| row["screen"] == DINNER).unwrap();
    assert_eq!(dinner["sender"], "Tom Becker", "the inbox row names who wrote, not the user's reply");
}

#[tokio::test]
async fn a_failed_send_keeps_nothing_and_gives_the_servers_reason() {
    let (mut kit, mailbox) = start(Mailbox::with_first_sync(fixture())).await;
    let thread = open(&mut kit, DINNER).await;
    mailbox.lock().unwrap().sends.push_back(Ok(ChangeResult::failed("550 no such user".into())));

    let answered = kit.action(send_action("send-3", reply_params(&thread, "Hello"))).await;

    let outcome = answered.answer.unwrap();
    assert_eq!((outcome.status, outcome.reason.as_deref()), (ActionStatus::Failed, Some("550 no such user")));
    assert!(answered.updates.is_empty());
    assert_eq!(count(&kit, "SELECT count(*) FROM sent"), 0);
}

#[tokio::test]
async fn an_unknown_send_is_unknown_and_keeps_nothing() {
    let (mut kit, mailbox) = start(Mailbox::with_first_sync(fixture())).await;
    let thread = open(&mut kit, DINNER).await;
    mailbox.lock().unwrap().sends.push_back(Ok(ChangeResult::of(ActionStatus::Unknown)));

    let answered = kit.action(send_action("send-4", reply_params(&thread, "Hello"))).await;

    assert_eq!(answered.answer.unwrap().status, ActionStatus::Unknown);
    assert_eq!(count(&kit, "SELECT count(*) FROM sent"), 0);
}

#[tokio::test]
async fn a_draft_the_connector_finds_invalid_is_refused() {
    let (mut kit, mailbox) = start(Mailbox::with_first_sync(fixture())).await;
    let thread = open(&mut kit, DINNER).await;
    mailbox.lock().unwrap().sends.push_back(Err(EnvelopeError::new(ErrorCode::Invalid, "x is not a mail address")));

    let answered = kit.action(send_action("send-5", reply_params(&thread, "Hello"))).await;

    let outcome = answered.answer.unwrap();
    assert_eq!((outcome.status, outcome.reason.as_deref()), (ActionStatus::Refused, Some("x is not a mail address")));
}

#[tokio::test]
async fn a_draft_without_recipients_or_of_another_shape_is_refused_without_the_connector() {
    let (mut kit, _) = start(Mailbox::with_first_sync(fixture())).await;
    let thread = open(&mut kit, DINNER).await;
    kit.take_calls();
    let mut nobody = reply_params(&thread, "Hello");
    nobody.insert("to".into(), json!([]));
    let mut extra = reply_params(&thread, "Hello");
    extra.insert("sending".into(), json!(true));

    for params in [nobody, extra] {
        let answered = kit.action(send_action("send-6", params)).await;
        assert_eq!(answered.answer.unwrap().status, ActionStatus::Refused);
    }
    assert!(calls_of(&kit, mail::SEND).is_empty());
}

#[tokio::test]
async fn an_address_left_typed_in_a_recipients_field_is_sent_to_and_other_text_stops_the_send() {
    let (mut kit, _) = start(Mailbox::with_first_sync(fixture())).await;
    let compose = open(&mut kit, "mail/compose").await;
    kit.take_calls();
    let typed = |to: &str, cc: &str| {
        submit_params(
            &compose,
            "body",
            &[("typing/to", json!(to)), ("typing/cc", json!(cc)), ("subject", json!("Hi")), ("text", json!("Hello"))],
        )
    };

    let answered = kit.action(send_action("send-7", typed(" orla@example.org ", ""))).await;
    assert_eq!(answered.answer.unwrap().status, ActionStatus::Done);
    let sent = calls_of(&kit, mail::SEND);
    assert_eq!(sent[0]["draft"]["to"], json!([{"name": null, "address": "orla@example.org"}]));

    kit.take_calls();
    let answered = kit.action(send_action("send-8", typed("orla@example.org", "tom@"))).await;
    let outcome = answered.answer.unwrap();
    assert_eq!((outcome.status, outcome.reason.as_deref()), (ActionStatus::Refused, Some("Pick or finish the address in Cc.")));
    assert!(calls_of(&kit, mail::SEND).is_empty());
}

#[tokio::test]
async fn the_compose_screens_start_a_new_mail_a_reply_to_all_and_a_forward() {
    let (mut kit, _) = start(Mailbox::with_first_sync(fixture())).await;

    let new_mail = open(&mut kit, "mail/compose").await;
    insta::assert_json_snapshot!("compose_new", new_mail);

    let reply_all = open(&mut kit, "mail/compose/reply-all/1").await;
    let draft = &reply_all.state["drafts"]["0"];
    let addresses = |field: &str| -> Vec<String> {
        draft[field].as_array().unwrap().iter().map(|person| person["address"].as_str().unwrap().to_string()).collect()
    };
    assert_eq!(addresses("to"), ["tom@example.org", "sam@example.org"]);
    assert_eq!(addresses("cc"), ["jo@example.org"]);

    let forward = open(&mut kit, "mail/compose/forward/1").await;
    let draft = &forward.state["drafts"]["0"];
    assert_eq!(draft["subject"], "Fwd: Re: Dinner on Friday?");
    assert!(draft["to"].as_array().unwrap().is_empty());
    assert!(draft["text"].as_str().unwrap().ends_with("gets in at 19:40."));

    let missing = kit.open("mail/compose/forward/99").await.answer;
    assert_eq!(missing.unwrap_err().code, ErrorCode::NotFound);
}

#[tokio::test]
async fn a_new_mail_sent_from_the_compose_screen_starts_a_fresh_draft_with_a_sent_note() {
    let (mut kit, _) = start(Mailbox::with_first_sync(fixture())).await;
    open(&mut kit, "mail/compose").await;
    let params: BTreeMap<String, Value> = [
        ("to", json!([{"name": "Mara Lind", "address": "mara@example.org"}])),
        ("cc", json!([])),
        ("bcc", json!([])),
        ("subject", json!("Tickets")),
        ("text", json!("I got two.")),
        ("in_reply_to", Value::Null),
        ("references", json!([])),
    ]
    .into_iter()
    .map(|(name, value)| (name.to_string(), value))
    .collect();

    let answered = kit.action(send_action("send-7", params)).await;

    assert_eq!(answered.answer.unwrap().status, ActionStatus::Done);
    let compose = update_of(&answered.updates, "mail/compose");
    assert_eq!(compose.state["sent"], "“Tickets” went to Mara Lind at 12:00.".replace("12:00", "13:00"));
    assert_eq!(compose.state["drafts"]["1"]["subject"], "");
    assert_eq!(count(&kit, "SELECT count(*) FROM sent WHERE thread IS NULL"), 1);
}
