//! The runner end to end: the real binary, fake processes behind `aio-test-pipe`, and TLS
//! clients with openssl-made certificates.

mod support;

use std::time::{Duration, Instant};

use aio_protocol::catalog::Badge;
use aio_protocol::envelope::{EnvelopeKind, ErrorCode, PROTOCOL_VERSION, RUNNER};
use aio_protocol::link::{
    ActionMessage, ActionStatus, AppsMessage, ClientMessage, CloseMessage, OpenMessage, RunnerMessage,
};
use aio_protocol::process::{ActionOutcome, ActionRequest};
use serde_json::{Value, json};

use support::*;

// Action ids are lower-case UUIDv7s (SPEC 4); the runner refuses anything else.
const SAME_ID: &str = "0193f1e0-0000-7000-8000-000000000001";
const SLOW_ID: &str = "0193f1e0-0000-7000-8000-000000000002";
const CRASH_ID: &str = "0193f1e0-0000-7000-8000-000000000003";
const SECRET_ID: &str = "0193f1e0-0000-7000-8000-000000000004";

fn action(id: &str) -> ClientMessage {
    ClientMessage::Action(ActionMessage {
        id: id.into(),
        screen: "mail/inbox".into(),
        action: "mail.mark_read".into(),
        params: [("thread".to_string(), json!("42"))].into(),
        base: Some(1),
    })
}

fn result_of(message: RunnerMessage) -> (String, ActionStatus) {
    match message {
        RunnerMessage::Result(result) => (result.id, result.status),
        other => panic!("expected a result, got {other:?}"),
    }
}

#[tokio::test]
async fn registers_routes_and_refuses_what_the_access_rules_forbid() {
    let world = World::new();
    let mail = world.add_process("app-mail", "app", "mail");
    let proton = world.add_process("conn-proton", "connector", "mail");
    let signal = world.add_process("conn-signal", "connector", "chat");
    let _runner = world.start_runner().await;
    let (mut mail, mut proton, mut signal) = (mail.accept().await, proton.accept().await, signal.accept().await);

    let early = mail.request(RUNNER, "secret.get", json!({"key": "x"})).await;
    assert_eq!(mail.response_to(&early).await.error.unwrap().code, ErrorCode::Refused, "register first");
    let wrong_name = signal.request(RUNNER, "register", json!(connector_registration("conn-other"))).await;
    assert_eq!(signal.response_to(&wrong_name).await.error.unwrap().code, ErrorCode::Refused);

    mail.register(app_registration("app-mail", vec![])).await;
    proton.register(connector_registration("conn-proton")).await;
    signal.register(connector_registration("conn-signal")).await;

    let mut spoofed = aio_protocol::envelope::Envelope::request("r1".into(), "conn-proton", "mail.folders", json!({}));
    spoofed.from = "app-other".into();
    mail.send(&spoofed).await;
    let request = proton.expect_request("mail.folders").await;
    assert_eq!(request.from, "app-mail", "the runner sets from");
    proton.answer(&request, json!({"folders": ["INBOX"]})).await;
    assert_eq!(mail.response_to("r1").await.body, Some(json!({"folders": ["INBOX"]})));

    let to_chat = mail.request("conn-signal", "chat.conversations", json!({})).await;
    assert_eq!(mail.response_to(&to_chat).await.error.unwrap().code, ErrorCode::Refused);
    let to_app = proton.request("app-mail", "mail.folders", json!({})).await;
    assert_eq!(proton.response_to(&to_app).await.error.unwrap().code, ErrorCode::Refused);
    signal.event("app-mail", "chat.message", json!({})).await;
    signal.expect_quiet().await;

    proton.event("", "mail.new", json!({"account": "fixture"})).await;
    let event = mail.recv().await;
    assert_eq!((event.kind, event.message.as_str(), event.from.as_str()), (EnvelopeKind::Event, "mail.new", "conn-proton"));
    mail.expect_quiet().await;
}

#[tokio::test]
async fn a_process_gets_only_its_own_secrets() {
    let world = World::new();
    world.write_keychain(json!({"conn-proton": {"imap_password": "s3cret"}, "app-mail": {"own": 1}}));
    let mail = world.add_process("app-mail", "app", "mail");
    let proton = world.add_process("conn-proton", "connector", "mail");
    let _runner = world.start_runner().await;
    let (mut mail, mut proton) = (mail.accept().await, proton.accept().await);
    mail.register(app_registration("app-mail", vec![])).await;
    proton.register(connector_registration("conn-proton")).await;

    let id = proton.request(RUNNER, "secret.get", json!({"key": "imap_password"})).await;
    assert_eq!(proton.response_to(&id).await.body, Some(json!({"value": "s3cret"})));
    let id = mail.request(RUNNER, "secret.get", json!({"key": "imap_password"})).await;
    let response = mail.response_to(&id).await;
    assert_eq!(response.error.unwrap().code, ErrorCode::NotFound);
    assert_eq!(response.body, None);
    let id = mail.request(RUNNER, "secret.get", json!({"key": "own"})).await;
    assert_eq!(mail.response_to(&id).await.body, Some(json!({"value": 1})));
}

#[tokio::test]
async fn a_process_puts_only_its_own_secrets() {
    let world = World::new();
    world.write_keychain(json!({"conn-proton": {"kept": 1}, "app-mail": {"imap_password": "mine"}}));
    let mail = world.add_process("app-mail", "app", "mail");
    let proton = world.add_process("conn-proton", "connector", "mail");
    let _runner = world.start_runner().await;
    let (mut mail, mut proton) = (mail.accept().await, proton.accept().await);
    mail.register(app_registration("app-mail", vec![])).await;
    proton.register(connector_registration("conn-proton")).await;

    let id = proton.request(RUNNER, "secret.put", json!({"key": "imap_password", "value": "bridge-pw"})).await;
    let response = proton.response_to(&id).await;
    assert!(response.error.is_none(), "{:?}", response.error);
    let id = proton.request(RUNNER, "secret.get", json!({"key": "imap_password"})).await;
    assert_eq!(proton.response_to(&id).await.body, Some(json!({"value": "bridge-pw"})));
    let id = mail.request(RUNNER, "secret.get", json!({"key": "imap_password"})).await;
    assert_eq!(mail.response_to(&id).await.body, Some(json!({"value": "mine"})), "another's entry is untouched");

    let for_another = mail
        .request(RUNNER, "secret.put", json!({"process": "conn-proton", "key": "imap_password", "value": "x"}))
        .await;
    assert_eq!(mail.response_to(&for_another).await.error.unwrap().code, ErrorCode::Invalid);
    let empty_key = mail.request(RUNNER, "secret.put", json!({"key": "", "value": "x"})).await;
    assert_eq!(mail.response_to(&empty_key).await.error.unwrap().code, ErrorCode::Invalid);

    let keychain: Value = serde_json::from_slice(&std::fs::read(world.data.join("keychain.json")).unwrap()).unwrap();
    assert_eq!(
        keychain,
        json!({"conn-proton": {"kept": 1, "imap_password": "bridge-pw"}, "app-mail": {"imap_password": "mine"}})
    );
}

#[tokio::test]
async fn restarts_a_crashed_process_and_answers_unavailable_meanwhile() {
    let world = World::new();
    let mail = world.add_process("app-mail", "app", "mail");
    let proton_slot = world.add_process("conn-proton", "connector", "mail");
    let _runner = world.start_runner().await;
    let (mut mail, mut proton) = (mail.accept().await, proton_slot.accept().await);
    mail.register(app_registration("app-mail", vec![])).await;
    proton.register(connector_registration("conn-proton")).await;

    let in_flight = mail.request("conn-proton", "mail.sync", json!({})).await;
    proton.expect_request("mail.sync").await;
    let crashed_at = Instant::now();
    drop(proton);
    let lost = mail.response_to(&in_flight).await.error.unwrap();
    assert_eq!(lost.code, ErrorCode::Unavailable);
    let meanwhile = mail.request("conn-proton", "mail.sync", json!({})).await;
    assert_eq!(mail.response_to(&meanwhile).await.error.unwrap().code, ErrorCode::Unavailable);
    assert!(crashed_at.elapsed() < Duration::from_secs(1), "answered within 1 s (Rule 7)");

    let mut proton = proton_slot.accept().await;
    assert!(crashed_at.elapsed() >= Duration::from_millis(900), "restarted after the 1 s delay");
    proton.register(connector_registration("conn-proton")).await;
    let again = mail.request("conn-proton", "mail.sync", json!({})).await;
    let request = proton.expect_request("mail.sync").await;
    proton.answer(&request, json!({"changes": []})).await;
    assert!(mail.response_to(&again).await.error.is_none());
}

#[tokio::test]
async fn notices_added_and_removed_folders_without_a_restart() {
    let world = World::new();
    let device = world.device("desktop");
    world.write_devices(&[(&device, "active")]);
    let runner = world.start_runner().await;
    let (mut client, apps) = TestClient::greeted(runner.listen, &device).await;
    assert!(apps.apps.is_empty());

    let mut mail = world.add_process("app-mail", "app", "mail").accept().await;
    mail.register(app_registration("app-mail", vec![])).await;
    let RunnerMessage::Apps(apps) = client.recv().await.unwrap() else { panic!("expected apps") };
    assert_eq!(apps.apps.iter().map(|app| app.name.as_str()).collect::<Vec<_>>(), ["app-mail"]);

    world.remove_process("app-mail");
    mail.expect_closed().await;
    let RunnerMessage::Apps(apps) = client.recv().await.unwrap() else { panic!("expected apps") };
    assert!(apps.apps.is_empty());
}

#[tokio::test]
async fn screens_are_opened_once_patched_for_every_viewer_and_closed_with_the_last() {
    let world = World::new();
    let device = world.device("desktop");
    world.write_devices(&[(&device, "active")]);
    let mail = world.add_process("app-mail", "app", "mail");
    let runner = world.start_runner().await;
    let mut mail = mail.accept().await;
    mail.register(app_registration("app-mail", vec![])).await;
    let (mut first, _) = TestClient::greeted(runner.listen, &device).await;
    let (mut second, _) = TestClient::greeted(runner.listen, &device).await;
    let open = ClientMessage::Open(OpenMessage { screen: "mail/inbox".into() });

    first.send(&open).await.unwrap();
    let ask = mail.expect_request("screen.open").await;
    assert_eq!(ask.body, Some(json!({"screen": "mail/inbox"})));
    mail.answer(&ask, inbox_document("Inbox")).await;
    let RunnerMessage::Screen(screen) = first.recv().await.unwrap() else { panic!("expected a screen") };
    assert_eq!(screen.document.version, 1);

    second.send(&open).await.unwrap();
    let RunnerMessage::Screen(screen) = second.recv().await.unwrap() else { panic!("expected a screen") };
    assert_eq!(screen.document.version, 1);
    mail.expect_quiet().await;

    let update = |title| json!({"screen": "mail/inbox", "document": inbox_document(title)});
    mail.event(RUNNER, "screen.update", update("Inbox")).await;
    mail.event(RUNNER, "screen.update", update("Inbox (1)")).await;
    for client in [&mut first, &mut second] {
        let RunnerMessage::Patch(patch) = client.recv().await.unwrap() else { panic!("expected a patch") };
        assert_eq!((patch.from, patch.to), (1, 2), "the unchanged update was dropped");
        assert!(patch.operations.contains(&json!({"op": "replace", "path": "/state/title", "value": "Inbox (1)"})));
    }

    let close = ClientMessage::Close(CloseMessage { screen: "mail/inbox".into() });
    first.send(&close).await.unwrap();
    mail.expect_quiet().await;
    second.send(&close).await.unwrap();
    let closed = mail.recv().await;
    assert_eq!((closed.kind, closed.message.as_str()), (EnvelopeKind::Event, "screen.close"));
    assert_eq!(closed.body, Some(json!({"screen": "mail/inbox"})));
}

#[tokio::test]
async fn an_action_id_that_is_not_a_lower_case_uuid_v7_is_refused_unforwarded() {
    let world = World::new();
    let device = world.device("desktop");
    world.write_devices(&[(&device, "active")]);
    let mail = world.add_process("app-mail", "app", "mail");
    let runner = world.start_runner().await;
    let mut mail = mail.accept().await;
    mail.register(app_registration("app-mail", vec![change_action("mail.mark_read", 30)])).await;
    let (mut client, _) = TestClient::greeted(runner.listen, &device).await;

    let upper_case = SAME_ID.to_uppercase();
    let version_4 = "0193f1e0-0000-4000-8000-000000000001";
    for id in [upper_case.as_str(), version_4, "a-1"] {
        client.send(&action(id)).await.unwrap();
        assert_eq!(result_of(client.recv().await.unwrap()), (id.to_string(), ActionStatus::Refused));
    }
    mail.expect_quiet().await;
}

#[tokio::test]
async fn one_action_id_from_two_connections_is_forwarded_once() {
    let world = World::new();
    let device = world.device("desktop");
    world.write_devices(&[(&device, "active")]);
    let mail = world.add_process("app-mail", "app", "mail");
    let runner = world.start_runner().await;
    let mut mail = mail.accept().await;
    mail.register(app_registration("app-mail", vec![change_action("mail.mark_read", 30)])).await;
    let (mut first, _) = TestClient::greeted(runner.listen, &device).await;
    let (mut second, _) = TestClient::greeted(runner.listen, &device).await;

    let same_id = action(SAME_ID);
    let (sent_first, sent_second) = tokio::join!(first.send(&same_id), second.send(&same_id));
    sent_first.unwrap();
    sent_second.unwrap();
    let forwarded = mail.expect_request("action").await;
    let request: ActionRequest = serde_json::from_value(forwarded.body.clone().unwrap()).unwrap();
    assert_eq!((request.id.as_str(), request.action.as_str(), request.base), (SAME_ID, "mail.mark_read", Some(1)));
    mail.expect_quiet().await;

    mail.answer(&forwarded, json!(ActionOutcome { status: ActionStatus::Done, reason: None })).await;
    assert_eq!(result_of(first.recv().await.unwrap()), (SAME_ID.into(), ActionStatus::Done));
    assert_eq!(result_of(second.recv().await.unwrap()), (SAME_ID.into(), ActionStatus::Done));

    first.send(&action(SAME_ID)).await.unwrap();
    assert_eq!(result_of(first.recv().await.unwrap()), (SAME_ID.into(), ActionStatus::Done));
    mail.expect_quiet().await;
}

#[tokio::test]
async fn a_change_that_times_out_is_unknown() {
    let world = World::new();
    let device = world.device("desktop");
    world.write_devices(&[(&device, "active")]);
    let mail = world.add_process("app-mail", "app", "mail");
    let runner = world.start_runner().await;
    let mut mail = mail.accept().await;
    mail.register(app_registration("app-mail", vec![change_action("mail.mark_read", 1)])).await;
    let (mut client, _) = TestClient::greeted(runner.listen, &device).await;

    client.send(&action(SLOW_ID)).await.unwrap();
    mail.expect_request("action").await;
    assert_eq!(result_of(client.recv().await.unwrap()), (SLOW_ID.into(), ActionStatus::Unknown));
}

#[tokio::test]
async fn an_unfinished_action_is_forwarded_again_after_a_runner_restart() {
    let world = World::new();
    let device = world.device("desktop");
    world.write_devices(&[(&device, "active")]);
    let slot = world.add_process("app-mail", "app", "mail");
    let runner = world.start_runner().await;
    let mut mail = slot.accept().await;
    mail.register(app_registration("app-mail", vec![change_action("mail.mark_read", 30)])).await;
    let (mut client, _) = TestClient::greeted(runner.listen, &device).await;
    client.send(&action(CRASH_ID)).await.unwrap();
    mail.expect_request("action").await;

    runner.kill().await;
    mail.expect_closed().await;
    let runner = world.start_runner().await;
    let mut mail = slot.accept().await;
    mail.register(app_registration("app-mail", vec![change_action("mail.mark_read", 30)])).await;
    let replayed = mail.expect_request("action").await;
    let request: ActionRequest = serde_json::from_value(replayed.body.clone().unwrap()).unwrap();
    assert_eq!(request.id, CRASH_ID);

    let (mut client, _) = TestClient::greeted(runner.listen, &device).await;
    client.send(&action(CRASH_ID)).await.unwrap();
    client.expect_quiet().await;
    mail.answer(&replayed, json!(ActionOutcome { status: ActionStatus::Done, reason: None })).await;
    assert_eq!(result_of(client.recv().await.unwrap()), (CRASH_ID.into(), ActionStatus::Done));
    mail.expect_quiet().await;
}

#[tokio::test]
async fn only_active_devices_connect_and_a_removed_one_is_closed() {
    let world = World::new();
    let (active, waiting, unknown, removed) =
        (world.device("active"), world.device("waiting"), world.device("unknown"), world.device("removed"));
    world.write_devices(&[(&active, "active"), (&waiting, "waiting"), (&removed, "active")]);
    let runner = world.start_runner().await;

    assert!(is_refused(runner.listen, &unknown).await, "an unknown certificate");
    assert!(is_refused(runner.listen, &waiting).await, "a waiting certificate");
    let (mut kept, _) = TestClient::greeted(runner.listen, &active).await;
    let (mut dropped, _) = TestClient::greeted(runner.listen, &removed).await;

    world.write_devices(&[(&active, "active"), (&waiting, "waiting")]);
    let removed_at = Instant::now();
    assert!(dropped.try_recv(Duration::from_secs(5)).await.is_err(), "the removed device's connection closes");
    assert!(removed_at.elapsed() < Duration::from_secs(2), "within 2 s");
    assert!(is_refused(runner.listen, &removed).await, "a removed certificate");
    assert_eq!(kept.try_recv(Duration::from_millis(200)).await, Ok(None), "the active device stays");
}

#[tokio::test]
async fn a_client_with_another_protocol_major_is_refused() {
    let world = World::new();
    let device = world.device("desktop");
    world.write_devices(&[(&device, "active")]);
    let runner = world.start_runner().await;
    let mut client = TestClient::connect(runner.listen, &device).await.unwrap();
    let welcome = client.hello(PROTOCOL_VERSION + 1).await.unwrap();
    assert!(welcome.refused);
    assert!(client.try_recv(Duration::from_secs(5)).await.is_err(), "then the runner closes the connection");
}

#[tokio::test]
async fn a_process_that_sends_a_line_over_16_mib_is_restarted() {
    let world = World::new();
    let slot = world.add_process("app-mail", "app", "mail");
    let _runner = world.start_runner().await;
    let mut mail = slot.accept().await;
    mail.register(app_registration("app-mail", vec![])).await;

    mail.send_raw(&vec![b' '; (16 << 20) + 1]).await;
    mail.expect_closed().await;
    let mut restarted = slot.accept().await;
    restarted.register(app_registration("app-mail", vec![])).await;
}

fn sign_in(id: &str) -> ClientMessage {
    ClientMessage::Action(ActionMessage {
        id: id.into(),
        screen: "mail/inbox".into(),
        action: "mail.sign_in".into(),
        params: [("answers".to_string(), json!({"password": "correct-horse-battery"}))].into(),
        base: None,
    })
}

fn secret_action(name: &str) -> aio_protocol::process::ActionDeclaration {
    aio_protocol::process::ActionDeclaration { secret: true, ..change_action(name, 30) }
}

/// Every file of the runner's own folder, actions.sqlite's WAL included, as one string.
fn runner_files(world: &World) -> String {
    std::fs::read_dir(world.data.join("runner"))
        .unwrap()
        .map(|entry| String::from_utf8_lossy(&std::fs::read(entry.unwrap().path()).unwrap()).into_owned())
        .collect()
}

#[tokio::test]
async fn a_secret_action_keeps_no_params_and_is_unknown_after_a_restart() {
    let world = World::new();
    let device = world.device("desktop");
    world.write_devices(&[(&device, "active")]);
    let slot = world.add_process("app-mail", "app", "mail");
    let runner = world.start_runner().await;
    let mut mail = slot.accept().await;
    mail.register(app_registration("app-mail", vec![secret_action("mail.sign_in")])).await;
    let (mut client, _) = TestClient::greeted(runner.listen, &device).await;

    client.send(&sign_in(SECRET_ID)).await.unwrap();
    let forwarded = mail.expect_request("action").await;
    let request: ActionRequest = serde_json::from_value(forwarded.body.unwrap()).unwrap();
    assert_eq!(request.params["answers"], json!({"password": "correct-horse-battery"}), "the app gets the params");
    assert!(runner_files(&world).contains(SECRET_ID), "the id is stored");
    assert!(!runner_files(&world).contains("correct-horse-battery"), "the params are not");

    runner.kill().await;
    mail.expect_closed().await;
    let runner = world.start_runner().await;
    let mut mail = slot.accept().await;
    mail.register(app_registration("app-mail", vec![secret_action("mail.sign_in")])).await;
    mail.expect_quiet().await;
    let (mut client, _) = TestClient::greeted(runner.listen, &device).await;
    client.send(&sign_in(SECRET_ID)).await.unwrap();
    assert_eq!(result_of(client.recv().await.unwrap()), (SECRET_ID.into(), ActionStatus::Unknown));
    mail.expect_quiet().await;
    assert!(!runner_files(&world).contains("correct-horse-battery"));
}

#[tokio::test]
async fn run_ready_appears_once_every_process_registered() {
    let world = World::new();
    let ready = world.data.join("run/ready");
    std::fs::create_dir_all(ready.parent().unwrap()).unwrap();
    std::fs::write(&ready, "stale").unwrap();
    let mail = world.add_process("app-mail", "app", "mail");
    let proton = world.add_process("conn-proton", "connector", "mail");
    let _runner = world.start_runner().await;
    let (mut mail, mut proton) = (mail.accept().await, proton.accept().await);
    assert!(!ready.exists(), "a stale run/ready is removed at start");

    mail.register(app_registration("app-mail", vec![])).await;
    tokio::time::sleep(QUIET).await;
    assert!(!ready.exists(), "conn-proton has not registered yet");
    proton.register(connector_registration("conn-proton")).await;
    let content = wait_for_file(&ready).await;
    assert_eq!(serde_json::from_slice::<Value>(&content).unwrap(), json!({"failed": []}));
}

#[tokio::test]
async fn run_ready_names_a_process_that_crashed_three_times_before_registering() {
    let world = World::new();
    let ready = world.data.join("run/ready");
    let mail = world.add_process("app-mail", "app", "mail");
    let broken = world.add_process("conn-proton", "connector", "mail");
    let _runner = world.start_runner().await;
    let mut mail = mail.accept().await;
    mail.register(app_registration("app-mail", vec![])).await;

    for crash in 1..=3 {
        drop(broken.accept().await);
        if crash < 3 {
            tokio::time::sleep(QUIET).await;
            assert!(!ready.exists(), "after {crash} crashes");
        }
    }
    let content = wait_for_file(&ready).await;
    assert_eq!(serde_json::from_slice::<Value>(&content).unwrap(), json!({"failed": ["conn-proton"]}));
}

async fn wait_for_file(file: &std::path::Path) -> Vec<u8> {
    let deadline = Instant::now() + PATIENCE;
    loop {
        if let Ok(content) = std::fs::read(file) {
            return content;
        }
        assert!(Instant::now() < deadline, "{} did not appear", file.display());
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

fn badges(apps: &AppsMessage) -> Vec<(String, Option<Badge>)> {
    apps.apps.iter().map(|app| (app.name.clone(), app.badge)).collect()
}

#[tokio::test]
async fn a_step_the_user_must_take_notifies_once_and_badges_the_app_until_linked() {
    let world = World::new();
    let device = world.device("desktop");
    world.write_devices(&[(&device, "active")]);
    let mail = world.add_process("app-mail", "app", "mail");
    let proton = world.add_process("conn-proton", "connector", "mail");
    let runner = world.start_runner().await;
    let (mut mail, mut proton) = (mail.accept().await, proton.accept().await);
    mail.register(app_registration("app-mail", vec![])).await;
    proton.register(connector_registration("conn-proton")).await;
    let (mut client, apps) = TestClient::greeted(runner.listen, &device).await;
    assert_eq!(badges(&apps), [("app-mail".to_string(), None)]);

    let login = json!({"kind": "login", "fields": [{"name": "password", "label": "Password", "secret": true}]});
    let needs = json!({"account": "me@example.org", "step": login});
    proton.event("", "needs_user", needs.clone()).await;
    assert_eq!(mail.recv().await.message, "needs_user", "the app still gets the event");
    let RunnerMessage::NeedsUser(message) = client.recv().await.unwrap() else { panic!("expected needs_user") };
    assert_eq!((message.app.as_str(), message.account.as_str(), &message.step), ("app-mail", "me@example.org", &login));
    let RunnerMessage::Apps(apps) = client.recv().await.unwrap() else { panic!("expected apps") };
    assert_eq!(badges(&apps), [("app-mail".to_string(), Some(Badge::Due))]);

    proton.event("", "needs_user", json!({"account": "me@example.org", "step": login, "problem": "Wrong"})).await;
    mail.recv().await;
    client.expect_quiet().await;

    let (mut later, apps) = TestClient::greeted(runner.listen, &device).await;
    assert_eq!(badges(&apps), [("app-mail".to_string(), Some(Badge::Due))], "a client that connects later sees it");

    let link =
        mail.request("conn-proton", "link", json!({"account": "me@example.org", "answers": {"password": "pw"}})).await;
    let request = proton.expect_request("link").await;
    proton.answer(&request, json!({})).await;
    assert!(mail.response_to(&link).await.error.is_none());
    for client in [&mut client, &mut later] {
        let RunnerMessage::Apps(apps) = client.recv().await.unwrap() else { panic!("expected apps") };
        assert_eq!(badges(&apps), [("app-mail".to_string(), None)]);
    }
}
