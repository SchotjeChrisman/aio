//! Signing in against a fake Bridge: a tonic server on a Unix socket with TLS, a token and
//! a socket folder laid out as the Bridge container shares it (bridge/entrypoint.sh).

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};

use aio_protocol::connector::{CODE_FIELD, LinkStep};
use aio_protocol::connector::{LINK, NEEDS_USER};
use aio_protocol::envelope::{Envelope, EnvelopeError, ErrorCode};
use conn_proton::account::Account;
use conn_proton::bridge::google::protobuf::{BoolValue, Empty, StringValue};
use conn_proton::bridge::proto::bridge_server::{Bridge, BridgeServer};
use conn_proton::bridge::proto::{
    EventStreamRequest, LoginErrorEvent, LoginErrorType, LoginEvent, LoginFinishedEvent,
    LoginRequest, LoginTfaRequestedEvent, StreamEvent, User, UserListResponse, UserState,
    login_event, stream_event,
};
use conn_proton::bridge::{IMAP_CERTIFICATE_FILE, SERVER_CONFIG_FILE};
use conn_proton::config::Config;
use conn_proton::runner_link::RunnerLink;
use conn_proton::sign_in::{PASSWORD_FIELD, Progress, SignIn, USERNAME_FIELD};
use serde_json::{Value, json};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt};
use tokio::net::UnixListener;
use tokio::sync::mpsc;
use tonic::codegen::BoxStream;
use tonic::codegen::tokio_stream::Stream;
use tonic::codegen::tokio_stream::wrappers::{UnboundedReceiverStream, UnixListenerStream};
use tonic::transport::{Identity, Server, ServerTlsConfig};
use tonic::{Request, Response, Status};

const TOKEN: &str = "0b9e4c1e-token";
const USERNAME: &str = "someone";
const PASSWORD: &str = "right password";
const CODE: &str = "123456";
const USER_ID: &str = "user-1";
const BRIDGE_PASSWORD: &str = "f8hS2mJ0yQ4u1kXc";
const SOCKET_NAME: &str = "bridge1234";
const ACCOUNT: &str = "someone@proton.me";

/// Bridge's login logic, as far as these tests need it: password, then a 2FA code. Like
/// Bridge, it quits when a client closes the event stream without StopEventStream.
#[derive(Default)]
struct FakeBridge {
    events: Mutex<Option<mpsc::UnboundedSender<Result<StreamEvent, Status>>>>,
    signed_in: Mutex<bool>,
    stopped: Arc<AtomicBool>,
    quit: Arc<AtomicBool>,
}

/// The event stream as the server holds it; tonic drops it when the client goes away.
struct EventStream {
    events: UnboundedReceiverStream<Result<StreamEvent, Status>>,
    stopped: Arc<AtomicBool>,
    quit: Arc<AtomicBool>,
}

impl Stream for EventStream {
    type Item = Result<StreamEvent, Status>;

    fn poll_next(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        Pin::new(&mut self.events).poll_next(context)
    }
}

impl Drop for EventStream {
    fn drop(&mut self) {
        if !self.stopped.load(Ordering::SeqCst) {
            self.quit.store(true, Ordering::SeqCst);
        }
    }
}

impl FakeBridge {
    fn send(&self, event: login_event::Event) {
        let event = StreamEvent {
            event: Some(stream_event::Event::Login(LoginEvent {
                event: Some(event),
            })),
        };
        let events = self.events.lock().unwrap();
        events
            .as_ref()
            .expect("the event stream is open")
            .send(Ok(event))
            .unwrap();
    }

    fn error(&self, kind: LoginErrorType) {
        self.send(login_event::Event::Error(LoginErrorEvent {
            r#type: kind as i32,
            message: String::new(),
        }));
    }
}

/// Bridge's passwords and codes arrive base64-encoded; these tests send only ASCII.
fn decoded(request: &LoginRequest) -> String {
    let text = String::from_utf8(request.password.clone()).unwrap();
    let alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let bits: String = text
        .trim_end_matches('=')
        .chars()
        .map(|symbol| format!("{:06b}", alphabet.find(symbol).expect("base64")))
        .collect();
    let bytes: Vec<u8> = bits
        .as_bytes()
        .as_chunks::<8>()
        .0
        .iter()
        .map(|byte| u8::from_str_radix(std::str::from_utf8(byte).unwrap(), 2).unwrap())
        .collect();
    String::from_utf8(bytes).unwrap()
}

#[tonic::async_trait]
impl Bridge for FakeBridge {
    async fn run_event_stream(
        &self,
        _: Request<EventStreamRequest>,
    ) -> Result<Response<BoxStream<StreamEvent>>, Status> {
        let (sender, receiver) = mpsc::unbounded_channel();
        *self.events.lock().unwrap() = Some(sender);
        Ok(Response::new(Box::pin(EventStream {
            events: UnboundedReceiverStream::new(receiver),
            stopped: self.stopped.clone(),
            quit: self.quit.clone(),
        })))
    }

    async fn stop_event_stream(&self, _: Request<Empty>) -> Result<Response<Empty>, Status> {
        self.stopped.store(true, Ordering::SeqCst);
        // Dropping the sender ends the stream.
        self.events.lock().unwrap().take();
        Ok(Response::new(Empty {}))
    }

    async fn set_is_telemetry_disabled(
        &self,
        _: Request<BoolValue>,
    ) -> Result<Response<Empty>, Status> {
        Ok(Response::new(Empty {}))
    }

    async fn set_is_automatic_update_on(
        &self,
        _: Request<BoolValue>,
    ) -> Result<Response<Empty>, Status> {
        Ok(Response::new(Empty {}))
    }

    async fn get_user_list(&self, _: Request<Empty>) -> Result<Response<UserListResponse>, Status> {
        let users = if *self.signed_in.lock().unwrap() {
            vec![user()]
        } else {
            Vec::new()
        };
        Ok(Response::new(UserListResponse { users }))
    }

    async fn login(&self, request: Request<LoginRequest>) -> Result<Response<Empty>, Status> {
        let request = request.into_inner();
        if request.username == USERNAME && decoded(&request) == PASSWORD {
            self.send(login_event::Event::TfaRequested(LoginTfaRequestedEvent {
                username: USERNAME.into(),
            }));
        } else {
            self.error(LoginErrorType::UsernamePasswordError);
        }
        Ok(Response::new(Empty {}))
    }

    async fn login2_fa(&self, request: Request<LoginRequest>) -> Result<Response<Empty>, Status> {
        if decoded(&request.into_inner()) == CODE {
            *self.signed_in.lock().unwrap() = true;
            self.send(login_event::Event::Finished(LoginFinishedEvent {
                user_id: USER_ID.into(),
                was_signed_out: false,
            }));
        } else {
            self.error(LoginErrorType::TfaError);
        }
        Ok(Response::new(Empty {}))
    }

    async fn get_user(&self, request: Request<StringValue>) -> Result<Response<User>, Status> {
        match request.into_inner().value.as_str() {
            USER_ID => Ok(Response::new(user())),
            _ => Err(Status::not_found("no such user")),
        }
    }
}

fn user() -> User {
    User {
        id: USER_ID.into(),
        username: USERNAME.into(),
        state: UserState::Connected as i32,
        password: BRIDGE_PASSWORD.as_bytes().to_vec(),
        addresses: vec!["someone@proton.me".into()],
        ..User::default()
    }
}

fn check_token(request: Request<()>) -> Result<Request<()>, Status> {
    match request.metadata().get("server-token") {
        Some(token) if token == TOKEN => Ok(request),
        _ => Err(Status::unauthenticated("invalid server token")),
    }
}

/// A socket folder with a running fake Bridge, removed when dropped.
struct FakeBridgeFolder {
    path: PathBuf,
    server: tokio::task::JoinHandle<()>,
}

impl Drop for FakeBridgeFolder {
    fn drop(&mut self) {
        self.server.abort();
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

/// A self-signed certificate marked as a CA for 127.0.0.1, as Bridge makes (certs/tls.go).
fn bridge_style_certificate() -> (String, String) {
    let mut params = rcgen::CertificateParams::new(vec!["127.0.0.1".to_string()]).unwrap();
    params.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Unconstrained);
    let key = rcgen::KeyPair::generate().unwrap();
    let certificate = params.self_signed(&key).unwrap();
    (certificate.pem(), key.serialize_pem())
}

/// `token` and `pinned_certificate` are what the folder's config tells the connector.
async fn fake_bridge(
    bridge: FakeBridge,
    token: &str,
    pinned_certificate: Option<&str>,
) -> FakeBridgeFolder {
    let path = std::env::temp_dir().join(format!(
        "conn-proton-bridge-{}",
        uuid::Uuid::now_v7().simple()
    ));
    std::fs::create_dir_all(&path).unwrap();
    let (certificate, key) = bridge_style_certificate();
    let config = serde_json::json!({
        "port": 0,
        "cert": pinned_certificate.unwrap_or(&certificate),
        "token": token,
        // As the Bridge container sees it; only the file name counts here.
        "fileSocketPath": format!("/run/bridge-socket/{SOCKET_NAME}"),
    });
    std::fs::write(path.join(SERVER_CONFIG_FILE), config.to_string()).unwrap();
    std::fs::write(path.join(IMAP_CERTIFICATE_FILE), &certificate).unwrap();

    let listener = UnixListener::bind(path.join(SOCKET_NAME)).unwrap();
    let tls = ServerTlsConfig::new().identity(Identity::from_pem(certificate, key));
    let service = BridgeServer::with_interceptor(bridge, check_token);
    let server = Server::builder().tls_config(tls).unwrap();
    let server = tokio::spawn(async move {
        server
            .serve_with_incoming(service, UnixListenerStream::new(listener))
            .await
            .unwrap();
    });
    FakeBridgeFolder { path, server }
}

fn answers(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect()
}

fn asks_login(progress: &Progress) -> bool {
    matches!(progress, Progress::Ask { step: LinkStep::Login { fields }, .. } if fields.iter().any(|field| field.name == USERNAME_FIELD))
}

#[tokio::test]
async fn a_wrong_password_then_a_wrong_code_then_the_right_one_signs_in() {
    let bridge = FakeBridge::default();
    let quit = bridge.quit.clone();
    let folder = fake_bridge(bridge, TOKEN, None).await;
    let (sign_in, first) = SignIn::start(&folder.path).await.unwrap();
    let mut sign_in = sign_in.expect("a sign-in to answer");
    assert!(asks_login(&first), "{first:?}");

    let wrong = sign_in
        .answer(&answers(&[
            (USERNAME_FIELD, USERNAME),
            (PASSWORD_FIELD, "wrong"),
        ]))
        .await
        .unwrap();
    assert!(asks_login(&wrong), "{wrong:?}");
    let Progress::Ask {
        problem: Some(problem),
        ..
    } = &wrong
    else {
        panic!("{wrong:?}")
    };
    assert_eq!(problem, "Wrong user name or password.");

    let code = sign_in
        .answer(&answers(&[
            (USERNAME_FIELD, USERNAME),
            (PASSWORD_FIELD, PASSWORD),
        ]))
        .await
        .unwrap();
    assert!(
        matches!(
            code,
            Progress::Ask {
                step: LinkStep::Code { .. },
                problem: None
            }
        ),
        "{code:?}"
    );

    let wrong_code = sign_in
        .answer(&answers(&[(CODE_FIELD, "000000")]))
        .await
        .unwrap();
    assert!(
        matches!(
            wrong_code,
            Progress::Ask {
                step: LinkStep::Code { .. },
                problem: Some(_)
            }
        ),
        "{wrong_code:?}"
    );

    let done = sign_in
        .answer(&answers(&[(CODE_FIELD, CODE)]))
        .await
        .unwrap();
    assert_eq!(
        done,
        Progress::SignedIn {
            bridge_password: BRIDGE_PASSWORD.into()
        }
    );
    drop(sign_in);
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(
        !quit.load(Ordering::SeqCst),
        "Bridge must keep running after the sign-in"
    );
}

#[tokio::test]
async fn a_missing_field_is_asked_again_without_calling_bridge() {
    let bridge = FakeBridge::default();
    let quit = bridge.quit.clone();
    let folder = fake_bridge(bridge, TOKEN, None).await;
    let (sign_in, _) = SignIn::start(&folder.path).await.unwrap();
    let mut sign_in = sign_in.expect("a sign-in to answer");
    let progress = sign_in
        .answer(&answers(&[(USERNAME_FIELD, USERNAME)]))
        .await
        .unwrap();
    assert!(asks_login(&progress), "{progress:?}");

    // Leaving in the middle closes the stream, which Bridge (and the fake) takes as quit.
    drop(sign_in);
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(quit.load(Ordering::SeqCst));
}

#[tokio::test]
async fn a_user_bridge_already_signed_in_needs_no_step() {
    let bridge = FakeBridge {
        signed_in: Mutex::new(true),
        ..FakeBridge::default()
    };
    let folder = fake_bridge(bridge, TOKEN, None).await;
    let (_, progress) = SignIn::start(&folder.path).await.unwrap();
    assert_eq!(
        progress,
        Progress::SignedIn {
            bridge_password: BRIDGE_PASSWORD.into()
        }
    );
}

#[tokio::test]
async fn a_wrong_token_is_refused() {
    let folder = fake_bridge(FakeBridge::default(), "not-the-token", None).await;
    let error = SignIn::start(&folder.path).await.err().expect("refused");
    assert!(error.to_string().contains("Unauthenticated"), "{error}");
}

#[tokio::test]
async fn a_server_with_another_certificate_is_refused() {
    let (other_certificate, _) = bridge_style_certificate();
    let folder = fake_bridge(FakeBridge::default(), TOKEN, Some(&other_certificate)).await;
    let error = SignIn::start(&folder.path).await.err().expect("refused");
    assert!(
        error.to_string().starts_with("bridge: connecting"),
        "{error}"
    );
}

/// The runner's side of the connector's socket: reads its lines and answers its requests.
struct FakeRunner {
    lines: tokio::io::Lines<tokio::io::BufReader<tokio::io::ReadHalf<tokio::io::DuplexStream>>>,
    writer: tokio::io::WriteHalf<tokio::io::DuplexStream>,
}

impl FakeRunner {
    async fn next(&mut self) -> Envelope {
        let line = tokio::time::timeout(Duration::from_secs(10), self.lines.next_line())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        serde_json::from_str(&line).unwrap()
    }

    async fn answer(&mut self, request: &Envelope, outcome: Result<Value, EnvelopeError>) {
        let mut line =
            serde_json::to_vec(&Envelope::response("answer".into(), request, outcome)).unwrap();
        line.push(b'\n');
        self.writer.write_all(&line).await.unwrap();
    }
}

fn request(message: &str, body: Value) -> Envelope {
    Envelope::request(
        uuid::Uuid::now_v7().to_string(),
        "conn-proton",
        message,
        body,
    )
}

/// An Account on the fake Bridge in `folder`, whose runner socket the returned FakeRunner holds.
fn account_with_fake_runner(folder: &FakeBridgeFolder) -> (Arc<Account>, FakeRunner, PathBuf) {
    let data_dir = std::env::temp_dir().join(format!(
        "conn-proton-account-{}",
        uuid::Uuid::now_v7().simple()
    ));
    std::fs::create_dir_all(&data_dir).unwrap();
    let (connector_side, runner_side) = tokio::io::duplex(64 * 1024);
    let (link, _requests) = RunnerLink::over(connector_side);
    let (reading, writer) = tokio::io::split(runner_side);
    let runner = FakeRunner {
        lines: tokio::io::BufReader::new(reading).lines(),
        writer,
    };
    let config = Config {
        account: ACCOUNT.into(),
        // Nothing listens there: the mail opens, its connection fails, as without a server.
        host: "127.0.0.1".into(),
        port: 9,
        user: ACCOUNT.into(),
        bridge: Some(folder.path.clone()),
        smtp_port: 9,
        address: None,
    };
    let account = Account::new(config, data_dir.clone(), link);
    (account, runner, data_dir)
}

#[tokio::test]
async fn a_runner_that_cannot_keep_the_password_still_gets_the_mail_opened() {
    let bridge = FakeBridge {
        signed_in: Mutex::new(true),
        ..FakeBridge::default()
    };
    let folder = fake_bridge(bridge, TOKEN, None).await;
    let (account, mut runner, data_dir) = account_with_fake_runner(&folder);

    let starting = tokio::spawn({
        let account = account.clone();
        async move { account.start().await }
    });
    let secret_get = runner.next().await;
    let not_found = EnvelopeError::new(ErrorCode::NotFound, "no such secret");
    runner.answer(&secret_get, Err(not_found)).await;
    let secret_put = runner.next().await;
    assert_eq!(secret_put.message, "secret.put");
    let no_such_message = EnvelopeError::new(ErrorCode::NotFound, "the runner has no such message");
    runner.answer(&secret_put, Err(no_such_message)).await;
    starting.await.unwrap().unwrap();

    let mail = account
        .handle(&request("mail.folders", json!({"account": ACCOUNT})))
        .await;
    assert_eq!(mail.unwrap_err().code, ErrorCode::Unavailable);
    let _ = std::fs::remove_dir_all(&data_dir);
}

#[tokio::test]
async fn without_a_kept_password_the_account_signs_in_keeps_the_password_and_opens_the_mail() {
    let bridge = FakeBridge::default();
    let quit = bridge.quit.clone();
    let folder = fake_bridge(bridge, TOKEN, None).await;
    let (account, mut runner, data_dir) = account_with_fake_runner(&folder);

    let starting = tokio::spawn({
        let account = account.clone();
        async move { account.start().await }
    });
    let secret_get = runner.next().await;
    assert_eq!(
        (secret_get.message.as_str(), &secret_get.body),
        ("secret.get", &Some(json!({"key": "imap_password"})))
    );
    runner
        .answer(
            &secret_get,
            Err(EnvelopeError::new(ErrorCode::NotFound, "no such secret")),
        )
        .await;
    let prompt = runner.next().await;
    assert_eq!(prompt.message, NEEDS_USER);
    starting.await.unwrap().unwrap();

    // Before signing in, mail requests are refused and the step is sent again.
    let early = account
        .handle(&request("mail.folders", json!({"account": ACCOUNT})))
        .await;
    assert_eq!(early.unwrap_err().code, ErrorCode::NeedsUser);
    assert_eq!(runner.next().await.message, NEEDS_USER);

    let link_with = |answers: Value| request(LINK, json!({"account": ACCOUNT, "answers": answers}));
    let code = account
        .handle(&link_with(
            json!({USERNAME_FIELD: USERNAME, PASSWORD_FIELD: PASSWORD}),
        ))
        .await
        .unwrap();
    assert_eq!(code["next"]["step"]["kind"], "code");

    let finishing = tokio::spawn({
        let account = account.clone();
        async move { account.handle(&link_with(json!({CODE_FIELD: CODE}))).await }
    });
    let secret_put = runner.next().await;
    assert_eq!(secret_put.message, "secret.put");
    assert_eq!(
        secret_put.body,
        Some(json!({"key": "imap_password", "value": BRIDGE_PASSWORD}))
    );
    runner.answer(&secret_put, Ok(json!({}))).await;
    assert_eq!(finishing.await.unwrap().unwrap(), json!({}));

    // Signed in: the mail service answers now (here, that its server is unreachable).
    let after = account
        .handle(&request("mail.folders", json!({"account": ACCOUNT})))
        .await;
    assert_eq!(after.unwrap_err().code, ErrorCode::Unavailable);
    assert!(
        !quit.load(Ordering::SeqCst),
        "Bridge must keep running after the sign-in"
    );
    let _ = std::fs::remove_dir_all(&data_dir);
}

/// The real Bridge image (bridge/), started with its socket folder at `AIO_TEST_BRIDGE` and
/// no account: the handshake, token and calls work, and the first step is the login form.
#[tokio::test]
#[ignore = "needs the Bridge container: set AIO_TEST_BRIDGE to its socket folder and run with --ignored"]
async fn the_real_bridge_asks_for_a_login() {
    let folder = std::env::var_os("AIO_TEST_BRIDGE").expect("AIO_TEST_BRIDGE");
    let (_, progress) = SignIn::start(std::path::Path::new(&folder)).await.unwrap();
    assert!(asks_login(&progress), "{progress:?}");
}
