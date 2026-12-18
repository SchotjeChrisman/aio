//! The runner end to end: the real binary, fake processes behind `aio-test-pipe`, and TLS
//! clients with openssl-made certificates.

mod support;

use std::time::{Duration, Instant};

use aio_protocol::envelope::{EnvelopeKind, ErrorCode, PROTOCOL_VERSION, RUNNER};
use aio_protocol::link::{ActionMessage, ActionStatus, ClientMessage, CloseMessage, OpenMessage, RunnerMessage};
use aio_protocol::process::{ActionOutcome, ActionRequest};
use serde_json::json;

use support::*;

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

    let same_id = action("a-1");
    let (sent_first, sent_second) = tokio::join!(first.send(&same_id), second.send(&same_id));
    sent_first.unwrap();
    sent_second.unwrap();
    let forwarded = mail.expect_request("action").await;
    let request: ActionRequest = serde_json::from_value(forwarded.body.clone().unwrap()).unwrap();
    assert_eq!((request.id.as_str(), request.action.as_str(), request.base), ("a-1", "mail.mark_read", Some(1)));
    mail.expect_quiet().await;

    mail.answer(&forwarded, json!(ActionOutcome { status: ActionStatus::Done, reason: None })).await;
    assert_eq!(result_of(first.recv().await.unwrap()), ("a-1".into(), ActionStatus::Done));
    assert_eq!(result_of(second.recv().await.unwrap()), ("a-1".into(), ActionStatus::Done));

    first.send(&action("a-1")).await.unwrap();
    assert_eq!(result_of(first.recv().await.unwrap()), ("a-1".into(), ActionStatus::Done));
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

    client.send(&action("slow")).await.unwrap();
    mail.expect_request("action").await;
    assert_eq!(result_of(client.recv().await.unwrap()), ("slow".into(), ActionStatus::Unknown));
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
    client.send(&action("crash-1")).await.unwrap();
    mail.expect_request("action").await;

    runner.kill().await;
    mail.expect_closed().await;
    let runner = world.start_runner().await;
    let mut mail = slot.accept().await;
    mail.register(app_registration("app-mail", vec![change_action("mail.mark_read", 30)])).await;
    let replayed = mail.expect_request("action").await;
    let request: ActionRequest = serde_json::from_value(replayed.body.clone().unwrap()).unwrap();
    assert_eq!(request.id, "crash-1");

    let (mut client, _) = TestClient::greeted(runner.listen, &device).await;
    client.send(&action("crash-1")).await.unwrap();
    client.expect_quiet().await;
    mail.answer(&replayed, json!(ActionOutcome { status: ActionStatus::Done, reason: None })).await;
    assert_eq!(result_of(client.recv().await.unwrap()), ("crash-1".into(), ActionStatus::Done));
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
