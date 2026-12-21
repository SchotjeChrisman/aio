//! The kit run end to end with a small counter app on the test kit.

use aio_protocol::catalog::{Component, TextProps};
use aio_protocol::envelope::{EnvelopeError, ErrorCode};
use aio_protocol::link::ActionStatus;
use aio_protocol::process::{ActionDeclaration, ActionOutcome, ActionRequest, AppRegistration, Clash, Effect};
use serde_json::{Value, json};

use crate::document::{document, element};
use crate::test_kit::{Script, TestKit};
use crate::{App, Context, DATABASE_FILE, Error, TempDataDir};

const COUNTER: &str = "conn-counter";
const MIGRATIONS: [&str; 1] = ["CREATE TABLE counts (name TEXT PRIMARY KEY, value INTEGER NOT NULL);"];

fn counter_app() -> App {
    let registration = AppRegistration {
        title: "Counter".into(),
        glyph: "Tasks".into(),
        start: "counter/count/main".into(),
        actions: Vec::new(),
    };
    let add = ActionDeclaration {
        name: "counter.add".into(),
        effect: Effect::Change,
        queueable: false,
        clash: Clash::Apply,
        timeout: 30,
        params: Value::Null,
        describe: None,
        secret: false,
    };
    App::new("app-counter", "0.1.0", registration)
        .migrations(&MIGRATIONS)
        .screen("count/{name}", |connection, params| {
            let name = params.get("name").expect("the route has a name").to_string();
            let value: i64 = connection
                .query_row("SELECT value FROM counts WHERE name = ?1", [&name], |row| row.get(0))
                .unwrap_or(0);
            let text = element(Component::Text(TextProps { text: format!("{name}: {value}").into(), muted: false, size: Default::default() }));
            Ok(document("text", json!({}), [("text".to_string(), text)].into()))
        })
        .action(add, add_counted)
        .on_event("counter.changed", |context, _| add_one(context, "event"))
        .on_start(|context| add_one(context, "start"))
}

/// Asks the connector how much to add, then writes it.
async fn add_counted(context: Context, action: ActionRequest) -> Result<ActionOutcome, Error> {
    let name = action.params.get("name").and_then(Value::as_str).unwrap_or("main").to_string();
    let step: i64 = context.call(COUNTER, "counter.step", &json!({})).await?;
    context
        .write(move |transaction| {
            transaction.execute(
                "INSERT INTO counts (name, value) VALUES (?1, ?2)
                 ON CONFLICT (name) DO UPDATE SET value = value + ?2",
                rusqlite::params![name, step],
            )?;
            Ok(())
        })
        .await?;
    Ok(ActionOutcome { status: ActionStatus::Done, reason: None })
}

async fn add_one(context: Context, name: &'static str) -> Result<(), Error> {
    context
        .write(move |transaction| {
            transaction.execute(
                "INSERT INTO counts (name, value) VALUES (?1, 1)
                 ON CONFLICT (name) DO UPDATE SET value = value + 1",
                [name],
            )?;
            Ok(())
        })
        .await
}

fn steps_of(step: i64) -> Script {
    Box::new(move |_, _| Ok(json!(step)))
}

async fn start_counter() -> TestKit {
    let mut kit = TestKit::start(counter_app(), TempDataDir::new(), vec![(COUNTER, steps_of(2))]).await.unwrap();
    kit.settle().await;
    kit
}

fn add(id: &str, name: &str) -> ActionRequest {
    ActionRequest {
        id: id.into(),
        action: "counter.add".into(),
        params: [("name".to_string(), json!(name))].into(),
        base: None,
    }
}

fn text_of(document: &aio_protocol::screen::ScreenDocument) -> String {
    match &document.elements["text"].component {
        Component::Text(TextProps { text: aio_protocol::screen::Bound::Value(text), .. }) => text.clone(),
        other => panic!("not a text: {other:?}"),
    }
}

#[tokio::test]
async fn registers_with_its_name_and_declared_actions() {
    let kit = start_counter().await;

    let registration = kit.registration();
    assert_eq!(registration.name, "app-counter");
    assert_eq!(registration.protocol, aio_protocol::envelope::PROTOCOL_VERSION);
    let app = registration.app.as_ref().unwrap();
    assert_eq!(app.actions.len(), 1);
    assert_eq!(app.actions[0].name, "counter.add");
}

#[tokio::test]
async fn runs_its_start_task_after_registering() {
    let mut kit = start_counter().await;

    let opened = kit.open("counter/count/start").await.answer.unwrap();

    assert_eq!(text_of(&opened), "start: 1");
    assert_eq!(opened.screen, "counter/count/start");
}

#[tokio::test]
async fn sends_open_screens_again_before_answering_an_action() {
    let mut kit = start_counter().await;
    kit.open("counter/count/main").await.answer.unwrap();
    kit.open("counter/count/other").await.answer.unwrap();

    let answered = kit.action(add("a1", "main")).await;

    assert_eq!(answered.answer.unwrap().status, ActionStatus::Done);
    let updated: Vec<(String, String)> =
        answered.updates.iter().map(|update| (update.screen.clone(), text_of(&update.document))).collect();
    assert_eq!(
        updated,
        [
            ("counter/count/main".to_string(), "main: 2".to_string()),
            ("counter/count/other".to_string(), "other: 0".to_string()),
        ]
    );
    let calls = kit.take_calls();
    assert_eq!(calls.len(), 1);
    assert_eq!((calls[0].connector.as_str(), calls[0].message.as_str()), (COUNTER, "counter.step"));
}

#[tokio::test]
async fn a_closed_screen_is_no_longer_sent() {
    let mut kit = start_counter().await;
    kit.open("counter/count/main").await.answer.unwrap();
    kit.close("counter/count/main").await;

    let answered = kit.action(add("a1", "main")).await;

    assert!(answered.updates.is_empty());
}

#[tokio::test]
async fn an_event_handler_writes_and_updates_open_screens() {
    let mut kit = start_counter().await;
    kit.open("counter/count/event").await.answer.unwrap();

    let updates = kit.event(COUNTER, "counter.changed", json!({})).await;

    assert_eq!(updates.len(), 1);
    assert_eq!(text_of(&updates[0].document), "event: 1");
}

#[tokio::test]
async fn a_connector_error_fails_the_action_and_writes_nothing() {
    let mut kit = start_counter().await;
    kit.open("counter/count/main").await.answer.unwrap();
    kit.script(COUNTER, Box::new(|_, _| Err(EnvelopeError::new(ErrorCode::Unavailable, "down"))));

    let answered = kit.action(add("a1", "main")).await;

    let outcome = answered.answer.unwrap();
    assert_eq!(outcome.status, ActionStatus::Failed);
    assert!(outcome.reason.unwrap().contains("down"));
    assert!(answered.updates.is_empty());
}

#[tokio::test]
async fn unknown_screens_and_actions_are_not_found() {
    let mut kit = start_counter().await;

    let screen = kit.open("counter/nothing").await.answer.unwrap_err();
    let other_app = kit.open("mail/count/main").await.answer.unwrap_err();
    let mut unknown = add("a1", "main");
    unknown.action = "counter.remove".into();
    let action = kit.action(unknown).await.answer.unwrap_err();

    assert_eq!(screen.code, ErrorCode::NotFound);
    assert_eq!(other_app.code, ErrorCode::NotFound);
    assert_eq!(action.code, ErrorCode::NotFound);
}

#[tokio::test]
async fn refuses_to_start_on_a_newer_schema() {
    let data = TempDataDir::new();
    let connection = rusqlite::Connection::open(data.path().join(DATABASE_FILE)).unwrap();
    connection.pragma_update(None, "user_version", 9).unwrap();
    drop(connection);

    let refused = TestKit::start(counter_app(), data, Vec::new()).await;

    assert!(matches!(refused, Err(Error::NewerSchema { found: 9, known: 1 })));
}
