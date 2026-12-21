//! A runner in a temporary folder, fake processes behind `aio-test-pipe`, and TLS clients
//! with test certificates made by the `openssl` command.

#![allow(dead_code)]

use std::collections::VecDeque;
use std::net::SocketAddr;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use aio_protocol::envelope::{Envelope, EnvelopeKind, PROTOCOL_VERSION, RUNNER};
use aio_protocol::link::{AppsMessage, ClientMessage, HelloMessage, RunnerMessage, WelcomeMessage};
use aio_protocol::process::{
    ActionDeclaration, AppRegistration, Clash, ConnectorRegistration, Effect, Register,
};
use aio_runner::BoxError;
use aio_runner::websocket::{self, Received, WebSocketCodec};
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{CryptoProvider, verify_tls12_signature, verify_tls13_signature};
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, ServerName, UnixTime};
use rustls::{ClientConfig, DigitallySignedStruct, SignatureScheme};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::{TcpStream, UnixListener};
use tokio::process::{Child, Command};
use tokio_rustls::TlsConnector;
use tokio_rustls::client::TlsStream;
use tokio_tungstenite::tungstenite::protocol::Role;

/// Long enough for a slow container, short enough to fail a hung test.
pub const PATIENCE: Duration = Duration::from_secs(15);
/// How long "nothing arrives" is watched for.
pub const QUIET: Duration = Duration::from_millis(400);

pub struct World {
    pub root: PathBuf,
    pub data: PathBuf,
    pub run: PathBuf,
    pub server_certificate: PathBuf,
    pub devices_file: PathBuf,
}

pub struct Device {
    pub certificate: PathBuf,
    pub key: PathBuf,
    pub fingerprint: String,
}

impl World {
    pub fn new() -> Self {
        let root = std::env::temp_dir().join(format!("aio-runner-test-{}", uuid::Uuid::now_v7()));
        let data = root.join("data");
        let run = root.join("run");
        for folder in [data.join("processes"), data.join("runner"), run.clone()] {
            std::fs::create_dir_all(folder).unwrap();
        }
        let server_certificate = root.join("server.crt");
        // ECDSA P-256: the Flutter client's TLS cannot check an Ed25519 server signature.
        openssl(&[
            "req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:P-256", "-nodes", "-days", "365",
            "-subj", "/CN=aio-runner-test", "-keyout", path(&data.join("runner/server.key")), "-out",
            path(&server_certificate),
        ]);
        let world = Self { devices_file: root.join("devices.json"), root, data, run, server_certificate };
        world.write_devices(&[]);
        world
    }

    /// An Ed25519 self-signed device certificate, as the client makes one.
    pub fn device(&self, name: &str) -> Device {
        let certificate = self.root.join(format!("{name}.crt"));
        let key = self.root.join(format!("{name}.key"));
        let der = self.root.join(format!("{name}.der"));
        openssl(&[
            "req", "-x509", "-newkey", "ed25519", "-nodes", "-days", "365", "-subj", &format!("/CN={name}"),
            "-keyout", path(&key), "-out", path(&certificate),
        ]);
        openssl(&["x509", "-in", path(&certificate), "-outform", "DER", "-out", path(&der)]);
        let digest = openssl(&["dgst", "-sha256", "-r", path(&der)]);
        let fingerprint = digest.split_whitespace().next().unwrap().to_owned();
        Device { certificate, key, fingerprint }
    }

    /// Replaces devices.json atomically, as the unlock service does.
    pub fn write_devices(&self, devices: &[(&Device, &str)]) {
        let entries: Vec<Value> = devices
            .iter()
            .map(|(device, state)| {
                json!({"name": "test", "fingerprint": device.fingerprint, "state": state, "added": "2026-12-18"})
            })
            .collect();
        let temporary = self.root.join("devices.json.tmp");
        std::fs::write(&temporary, serde_json::to_vec(&entries).unwrap()).unwrap();
        std::fs::rename(temporary, &self.devices_file).unwrap();
    }

    pub fn write_keychain(&self, keychain: Value) {
        std::fs::write(self.data.join("keychain.json"), serde_json::to_vec(&keychain).unwrap()).unwrap();
    }

    /// Installs a process folder whose command is `aio-test-pipe`; the returned slot
    /// accepts each start of it.
    pub fn add_process(&self, name: &str, kind: &str, of_kind: &str) -> ProcessSlot {
        let test_socket = self.root.join(format!("{name}.test.sock"));
        let listener = UnixListener::bind(&test_socket).unwrap();
        // As root the runner starts the process under its own uid, which must reach this socket.
        std::fs::set_permissions(&test_socket, std::fs::Permissions::from_mode(0o666)).unwrap();
        let mut manifest = json!({
            "name": name, "kind": kind, "protocol": PROTOCOL_VERSION,
            "command": [env!("CARGO_BIN_EXE_aio-test-pipe"), path(&test_socket)],
        });
        let kind_field = if kind == "app" { "app_kind" } else { "serves" };
        manifest[kind_field] = json!(of_kind);
        // Built in staging and renamed into place, as `aio-unlock install` does.
        let staging = self.data.join("processes/.staging").join(name);
        std::fs::create_dir_all(&staging).unwrap();
        std::fs::write(staging.join("manifest.json"), serde_json::to_vec(&manifest).unwrap()).unwrap();
        std::fs::rename(&staging, self.data.join("processes").join(name)).unwrap();
        ProcessSlot { name: name.to_owned(), listener }
    }

    pub fn remove_process(&self, name: &str) {
        std::fs::remove_dir_all(self.data.join("processes").join(name)).unwrap();
    }

    pub async fn start_runner(&self) -> Runner {
        let listen = free_address();
        let child = Command::new(env!("CARGO_BIN_EXE_aio-runner"))
            .args(["--data", path(&self.data), "--run", path(&self.run), "--listen", &listen.to_string()])
            .args(["--certificate", path(&self.server_certificate), "--devices", path(&self.devices_file)])
            .stdin(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        let deadline = tokio::time::Instant::now() + PATIENCE;
        while TcpStream::connect(listen).await.is_err() {
            assert!(tokio::time::Instant::now() < deadline, "the runner did not start listening");
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        Runner { child, listen }
    }
}

impl Drop for World {
    fn drop(&mut self) {
        // A leftover temporary folder is harmless; the test's own result matters more.
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

pub struct Runner {
    child: Child,
    pub listen: SocketAddr,
}

impl Runner {
    /// SIGKILL: no chance to tidy up, like a crash or a power cut.
    pub async fn kill(mut self) {
        self.child.kill().await.unwrap();
    }
}

pub struct ProcessSlot {
    pub name: String,
    listener: UnixListener,
}

impl ProcessSlot {
    /// Waits for the runner to start the process.
    pub async fn accept(&self) -> FakeProcess {
        let (stream, _) = tokio::time::timeout(PATIENCE, self.listener.accept())
            .await
            .unwrap_or_else(|_| panic!("{} was not started", self.name))
            .unwrap();
        let (reader, writer) = stream.into_split();
        FakeProcess { name: self.name.clone(), reader: BufReader::new(reader), writer }
    }
}

pub struct FakeProcess {
    pub name: String,
    reader: BufReader<OwnedReadHalf>,
    writer: OwnedWriteHalf,
}

impl FakeProcess {
    pub async fn send(&mut self, envelope: &Envelope) {
        let mut line = serde_json::to_vec(envelope).unwrap();
        line.push(b'\n');
        self.writer.write_all(&line).await.unwrap();
    }

    /// Bytes as they are, for lines the runner must refuse. A runner that closes the socket
    /// halfway makes the write fail, which is the point.
    pub async fn send_raw(&mut self, bytes: &[u8]) {
        let _ = self.writer.write_all(bytes).await;
    }

    pub async fn request(&mut self, to: &str, message: &str, body: Value) -> String {
        let id = uuid::Uuid::now_v7().to_string();
        self.send(&Envelope::request(id.clone(), to, message, body)).await;
        id
    }

    pub async fn event(&mut self, to: &str, message: &str, body: Value) {
        self.send(&Envelope::event(uuid::Uuid::now_v7().to_string(), to, message, body)).await;
    }

    pub async fn answer(&mut self, request: &Envelope, body: Value) {
        self.send(&Envelope::response(uuid::Uuid::now_v7().to_string(), request, Ok(body))).await;
    }

    pub async fn recv(&mut self) -> Envelope {
        self.try_recv(PATIENCE).await.unwrap_or_else(|| panic!("{} got nothing", self.name))
    }

    /// None when nothing arrives in time.
    pub async fn try_recv(&mut self, wait: Duration) -> Option<Envelope> {
        let mut line = String::new();
        match tokio::time::timeout(wait, self.reader.read_line(&mut line)).await {
            Err(_) => None,
            Ok(Ok(0)) => panic!("{}: the runner closed the socket", self.name),
            Ok(read) => {
                read.unwrap();
                Some(serde_json::from_str(&line).unwrap())
            }
        }
    }

    pub async fn expect_quiet(&mut self) {
        if let Some(envelope) = self.try_recv(QUIET).await {
            panic!("{} expected nothing, got {} {:?}", self.name, envelope.message, envelope.kind);
        }
    }

    /// The response to request `id`.
    pub async fn response_to(&mut self, id: &str) -> Envelope {
        let envelope = self.recv().await;
        assert_eq!(envelope.kind, EnvelopeKind::Response, "{}: {envelope:?}", self.name);
        assert_eq!(envelope.reply_to.as_deref(), Some(id));
        envelope
    }

    pub async fn expect_request(&mut self, message: &str) -> Envelope {
        let envelope = self.recv().await;
        assert_eq!((envelope.kind, envelope.message.as_str()), (EnvelopeKind::Request, message), "{envelope:?}");
        envelope
    }

    pub async fn register(&mut self, registration: Register) {
        let id = self.request(RUNNER, "register", json!(registration)).await;
        let response = self.response_to(&id).await;
        assert!(response.error.is_none(), "{} was not registered: {:?}", self.name, response.error);
    }

    /// Waits until the runner side of the pipe is gone.
    pub async fn expect_closed(&mut self) {
        let mut rest = Vec::new();
        tokio::time::timeout(PATIENCE, self.reader.read_to_end(&mut rest))
            .await
            .expect("the process was not stopped")
            .unwrap();
    }
}

pub fn app_registration(name: &str, actions: Vec<ActionDeclaration>) -> Register {
    Register {
        name: name.into(),
        version: "0.1.0".into(),
        protocol: PROTOCOL_VERSION,
        app: Some(AppRegistration { title: "Mail".into(), glyph: "Mail".into(), start: "mail/inbox".into(), actions }),
        connector: None,
    }
}

pub fn connector_registration(name: &str) -> Register {
    Register {
        name: name.into(),
        version: "0.1.0".into(),
        protocol: PROTOCOL_VERSION,
        app: None,
        connector: Some(ConnectorRegistration { accounts: vec!["fixture".into()] }),
    }
}

pub fn change_action(name: &str, timeout: u32) -> ActionDeclaration {
    ActionDeclaration {
        name: name.into(),
        effect: Effect::Change,
        queueable: true,
        clash: Clash::SkipIfGone,
        timeout,
        params: json!({}),
        describe: None,
        secret: false,
    }
}

pub fn inbox_document(title: &str) -> Value {
    json!({
        "screen": "mail/inbox", "version": 0, "catalog": 1, "root": "page",
        "state": {"title": title}, "elements": {}
    })
}

pub struct TestClient {
    stream: TlsStream<TcpStream>,
    codec: WebSocketCodec,
    received: VecDeque<String>,
}

impl TestClient {
    pub async fn connect(listen: SocketAddr, device: &Device) -> Result<Self, BoxError> {
        let provider = Arc::new(ring_provider());
        let certificate = CertificateDer::from_pem_file(&device.certificate)?;
        let key = PrivateKeyDer::from_pem_file(&device.key)?;
        let config = ClientConfig::builder_with_provider(provider.clone())
            .with_protocol_versions(&[&rustls::version::TLS13])?
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(AnyServer(provider)))
            .with_client_auth_cert(vec![certificate], key)?;
        let tcp = TcpStream::connect(listen).await?;
        let tls = TlsConnector::from(Arc::new(config)).connect(ServerName::try_from("localhost")?, tcp).await?;
        let stream = websocket::connect(tls, "wss://localhost/v1/ws").await?;
        Ok(Self { stream, codec: WebSocketCodec::new(Role::Client), received: VecDeque::new() })
    }

    /// Connects and says hello; returns the welcome and the first apps message.
    pub async fn greeted(listen: SocketAddr, device: &Device) -> (Self, AppsMessage) {
        let mut client = Self::connect(listen, device).await.unwrap();
        let welcome = client.hello(PROTOCOL_VERSION).await.unwrap();
        assert!(!welcome.refused);
        let RunnerMessage::Apps(apps) = client.recv().await.unwrap() else { panic!("expected apps") };
        (client, apps)
    }

    pub async fn hello(&mut self, protocol: u32) -> Result<WelcomeMessage, String> {
        let hello = HelloMessage { client_version: "test".into(), protocol, catalog: 1, saved: vec![] };
        self.send(&ClientMessage::Hello(hello)).await.map_err(|error| error.to_string())?;
        match self.recv().await? {
            RunnerMessage::Welcome(welcome) => Ok(welcome),
            other => Err(format!("expected welcome, got {other:?}")),
        }
    }

    pub async fn send(&mut self, message: &ClientMessage) -> Result<(), BoxError> {
        self.codec.send(serde_json::to_string(message)?)?;
        self.stream.write_all(&self.codec.take_outgoing()).await?;
        Ok(())
    }

    pub async fn recv(&mut self) -> Result<RunnerMessage, String> {
        self.try_recv(PATIENCE).await?.ok_or_else(|| "nothing arrived".to_string())
    }

    /// Ok(None) when nothing arrives in time; Err when the connection ended.
    pub async fn try_recv(&mut self, wait: Duration) -> Result<Option<RunnerMessage>, String> {
        let deadline = tokio::time::Instant::now() + wait;
        let mut buffer = vec![0; 64 * 1024];
        loop {
            if let Some(text) = self.received.pop_front() {
                return serde_json::from_str(&text).map(Some).map_err(|error| error.to_string());
            }
            let count = match tokio::time::timeout_at(deadline, self.stream.read(&mut buffer)).await {
                Err(_) => return Ok(None),
                Ok(Err(error)) => return Err(format!("read failed: {error}")),
                Ok(Ok(0)) => return Err("closed".into()),
                Ok(Ok(count)) => count,
            };
            for received in self.codec.receive(&buffer[..count]).map_err(|error| error.to_string())? {
                match received {
                    Received::Text(text) => self.received.push_back(text),
                    Received::Closed => return Err("closed".into()),
                }
            }
            self.stream.write_all(&self.codec.take_outgoing()).await.map_err(|error| error.to_string())?;
        }
    }

    pub async fn expect_quiet(&mut self) {
        match self.try_recv(QUIET).await {
            Ok(None) => {}
            other => panic!("expected nothing, got {other:?}"),
        }
    }
}

/// True when the runner lets the device get no welcome.
pub async fn is_refused(listen: SocketAddr, device: &Device) -> bool {
    match TestClient::connect(listen, device).await {
        Err(_) => true,
        Ok(mut client) => client.hello(PROTOCOL_VERSION).await.is_err(),
    }
}

/// The test trusts any server certificate; the runner's own checks are under test.
#[derive(Debug)]
struct AnyServer(Arc<CryptoProvider>);

impl ServerCertVerifier for AnyServer {
    fn verify_server_cert(
        &self,
        _end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        certificate: &CertificateDer<'_>,
        signature: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls12_signature(message, certificate, signature, &self.0.signature_verification_algorithms)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        certificate: &CertificateDer<'_>,
        signature: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls13_signature(message, certificate, signature, &self.0.signature_verification_algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.0.signature_verification_algorithms.supported_schemes()
    }
}

#[allow(deprecated)]
fn ring_provider() -> CryptoProvider {
    rustls::crypto::ring::default_provider()
}

fn openssl(args: &[&str]) -> String {
    let output = std::process::Command::new("openssl").args(args).output().expect("openssl runs");
    assert!(output.status.success(), "openssl {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap()
}

fn path(path: &Path) -> &str {
    path.to_str().unwrap()
}

fn free_address() -> SocketAddr {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.local_addr().unwrap()
}
