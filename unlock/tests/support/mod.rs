//! A service in a temporary folder with a stand-in host, and TLS clients with device
//! certificates made by rcgen, as the client makes them (Ed25519, self-signed).

#![allow(dead_code)]

use std::io;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use aio_unlock::crypto::fingerprint;
use aio_unlock::host::{CommandOutput, Host};
use aio_unlock::settings::{Limits, Paths, ServeSettings};
use aio_unlock::{LockState, Running, certificate};
use rcgen::{CertificateParams, KeyPair, PKCS_ED25519};
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{CryptoProvider, verify_tls12_signature, verify_tls13_signature};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName, UnixTime};
use rustls::{ClientConfig, DigitallySignedStruct, SignatureScheme};
use serde_json::Value;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;
use tokio_rustls::client::TlsStream;

pub const PASSPHRASE: &str = "correct horse battery";
pub const UNITS: [&str; 4] = [
    "aio-radicale.service",
    "aio-bridge.service",
    "aio-signal-cli.service",
    "aio.service",
];
/// Long enough for a slow container, short enough to fail a hung test.
pub const PATIENCE: Duration = Duration::from_secs(10);

/// What the stand-in host has been asked, and the volume it pretends to have.
#[derive(Default)]
pub struct HostState {
    pub calls: Vec<(String, Vec<String>, Option<Vec<u8>>)>,
    pub is_open: bool,
    pub is_mounted: bool,
    /// Whether run/ready existed when the first unit was started.
    pub ready_existed_at_start: Option<bool>,
}

/// Plays cryptsetup, mount, systemctl, chown and df. Starting the last unit writes
/// run/ready, as the runner would once every process has registered.
pub struct FakeHost {
    pub state: Mutex<HostState>,
    pub ready_file: PathBuf,
    pub writes_ready: bool,
    pub open_delay: Duration,
    pub failing_unit: Option<String>,
    pub free_bytes: u64,
    /// The keys cryptsetup accepts.
    pub keys: Vec<Vec<u8>>,
}

impl FakeHost {
    pub fn new(paths: &Paths) -> Self {
        Self {
            state: Mutex::new(HostState::default()),
            ready_file: paths.ready_file(),
            writes_ready: true,
            open_delay: Duration::ZERO,
            failing_unit: None,
            free_bytes: 50_000_000_000,
            keys: vec![PASSPHRASE.as_bytes().to_vec()],
        }
    }

    pub fn calls_to(&self, program: &str) -> Vec<(Vec<String>, Option<Vec<u8>>)> {
        let state = self.state.lock().unwrap();
        state
            .calls
            .iter()
            .filter(|(name, ..)| name == program)
            .map(|(_, args, stdin)| (args.clone(), stdin.clone()))
            .collect()
    }

    pub fn commands(&self) -> Vec<String> {
        let state = self.state.lock().unwrap();
        state
            .calls
            .iter()
            .map(|(program, args, _)| format!("{program} {}", args.join(" ")))
            .collect()
    }

    fn answer(&self, program: &str, args: &[String], stdin: Option<&[u8]>) -> CommandOutput {
        let first = args.first().map(String::as_str).unwrap_or("");
        match (program, first) {
            ("cryptsetup", "open") => {
                std::thread::sleep(self.open_delay);
                if !self.keys.iter().any(|key| Some(key.as_slice()) == stdin) {
                    return exit(2, "", "No key available with this passphrase.\n");
                }
                self.state.lock().unwrap().is_open = true;
                exit(0, "", "")
            }
            ("cryptsetup", "close") => {
                self.state.lock().unwrap().is_open = false;
                exit(0, "", "")
            }
            ("cryptsetup", "status") => exit(
                if self.state.lock().unwrap().is_open {
                    0
                } else {
                    4
                },
                "",
                "",
            ),
            ("mountpoint", _) => exit(
                if self.state.lock().unwrap().is_mounted {
                    0
                } else {
                    1
                },
                "",
                "",
            ),
            ("mount", _) => {
                self.state.lock().unwrap().is_mounted = true;
                exit(0, "", "")
            }
            ("umount", _) => {
                self.state.lock().unwrap().is_mounted = false;
                exit(0, "", "")
            }
            ("systemctl", "start") => self.start_unit(&args[1]),
            ("df", _) => exit(0, &format!("Avail\n{}\n", self.free_bytes), ""),
            _ => exit(0, "", ""),
        }
    }

    fn start_unit(&self, unit: &str) -> CommandOutput {
        let mut state = self.state.lock().unwrap();
        state
            .ready_existed_at_start
            .get_or_insert(self.ready_file.exists());
        if self.failing_unit.as_deref() == Some(unit) {
            return exit(1, "", "Job failed.\n");
        }
        if self.writes_ready && unit == UNITS[UNITS.len() - 1] {
            std::fs::create_dir_all(self.ready_file.parent().unwrap()).unwrap();
            std::fs::write(&self.ready_file, "").unwrap();
        }
        exit(0, "", "")
    }
}

impl Host for FakeHost {
    fn run(
        &self,
        program: &str,
        args: &[String],
        stdin: Option<&[u8]>,
    ) -> io::Result<CommandOutput> {
        self.state.lock().unwrap().calls.push((
            program.into(),
            args.to_vec(),
            stdin.map(<[u8]>::to_vec),
        ));
        Ok(self.answer(program, args, stdin))
    }
}

fn exit(code: i32, stdout: &str, stderr: &str) -> CommandOutput {
    CommandOutput {
        exit_code: Some(code),
        stdout: stdout.into(),
        stderr: stderr.into(),
    }
}

pub struct World {
    pub root: PathBuf,
    pub paths: Paths,
    pub pair_port: u16,
}

impl World {
    pub fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "aio-unlock-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&root);
        let paths = Paths {
            state_dir: root.join("state"),
            shared_dir: root.join("state/shared"),
            run_dir: root.join("run"),
            image: root.join("srv/volume.img"),
            data: root.join("srv/data"),
        };
        std::fs::create_dir_all(&paths.shared_dir).unwrap();
        std::fs::create_dir_all(&paths.data).unwrap();
        let made = certificate::make(std::time::SystemTime::now()).unwrap();
        std::fs::write(paths.server_key_file(), made.key_pem).unwrap();
        std::fs::write(paths.server_certificate_file(), made.certificate_pem).unwrap();
        std::fs::write(paths.devices_file(), "[]").unwrap();
        Self {
            root,
            paths,
            pair_port: free_port(),
        }
    }

    pub fn host(&self) -> FakeHost {
        FakeHost::new(&self.paths)
    }

    pub async fn start(&self, host: Arc<FakeHost>, limits: Limits) -> Running {
        let settings = ServeSettings {
            paths: self.paths.clone(),
            listen: "127.0.0.1".parse().unwrap(),
            port: 0,
            pair_port: self.pair_port,
            units: UNITS.map(String::from).to_vec(),
        };
        let running = aio_unlock::start(settings, limits, host).await.unwrap();
        wait_until(|| running.service.lock_state() != LockState::Unlocking).await;
        running
    }

    pub fn pair_address(&self) -> SocketAddr {
        SocketAddr::from(([127, 0, 0, 1], self.pair_port))
    }

    /// Writes a device straight into devices.json, before the service starts.
    pub fn write_devices(&self, devices: &[(&Device, &str)]) {
        let list: Vec<Value> = devices
            .iter()
            .map(|(device, state)| {
                serde_json::json!({"name": device.name, "fingerprint": device.fingerprint, "state": state, "added": "2026-12-21T00:00:00Z"})
            })
            .collect();
        std::fs::write(
            self.paths.devices_file(),
            serde_json::to_string(&list).unwrap(),
        )
        .unwrap();
    }

    pub fn read_json(&self, path: PathBuf) -> Value {
        serde_json::from_slice(
            &std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display())),
        )
        .unwrap()
    }
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// A port nobody listens on, so a test can say "7444 is closed" at a fixed address.
fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

pub async fn wait_until(mut condition: impl FnMut() -> bool) {
    let deadline = tokio::time::Instant::now() + PATIENCE;
    while !condition() {
        assert!(
            tokio::time::Instant::now() < deadline,
            "the condition never held"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

pub struct Device {
    pub name: String,
    pub fingerprint: String,
    certificate: CertificateDer<'static>,
    key: PrivatePkcs8KeyDer<'static>,
}

impl Device {
    pub fn new(name: &str) -> Self {
        let key = KeyPair::generate_for(&PKCS_ED25519).unwrap();
        let certificate = CertificateParams::new(vec![name.to_string()])
            .unwrap()
            .self_signed(&key)
            .unwrap();
        Self {
            name: name.into(),
            fingerprint: fingerprint(certificate.der()),
            certificate: certificate.der().clone(),
            key: PrivatePkcs8KeyDer::from(key.serialize_der()),
        }
    }

    /// A finished TLS handshake. With TLS 1.3 a refused certificate shows only on the first
    /// read, so use `request` to tell whether the server let the device in.
    pub async fn connect(&self, address: SocketAddr) -> io::Result<TlsStream<TcpStream>> {
        let provider = Arc::new(ring_provider());
        let config = ClientConfig::builder_with_provider(provider.clone())
            .with_protocol_versions(&[&rustls::version::TLS13])
            .unwrap()
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(AnyServer(provider)))
            .with_client_auth_cert(
                vec![self.certificate.clone()],
                PrivateKeyDer::Pkcs8(self.key.clone_key()),
            )
            .unwrap();
        let tcp = TcpStream::connect(address).await?;
        TlsConnector::from(Arc::new(config))
            .connect(ServerName::try_from("aio").unwrap(), tcp)
            .await
    }

    pub async fn request(
        &self,
        address: SocketAddr,
        method: &str,
        path: &str,
        body: Option<Value>,
    ) -> io::Result<Answer> {
        let body = body.map(|body| body.to_string()).unwrap_or_default();
        let head = format!(
            "{method} {path} HTTP/1.1\r\nhost: aio\r\ncontent-length: {}\r\n\r\n",
            body.len()
        );
        self.send_raw(address, format!("{head}{body}").as_bytes())
            .await
    }

    pub async fn send_raw(&self, address: SocketAddr, bytes: &[u8]) -> io::Result<Answer> {
        let mut tls = self.connect(address).await?;
        tls.write_all(bytes).await?;
        read_answer(&mut tls).await
    }
}

pub async fn read_answer(tls: &mut TlsStream<TcpStream>) -> io::Result<Answer> {
    let mut raw = Vec::new();
    tokio::time::timeout(PATIENCE, tls.read_to_end(&mut raw))
        .await
        .map_err(io::Error::other)??;
    Answer::parse(&String::from_utf8_lossy(&raw))
}

#[derive(Debug)]
pub struct Answer {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Value,
}

impl Answer {
    fn parse(raw: &str) -> io::Result<Self> {
        let (head, body) = raw
            .split_once("\r\n\r\n")
            .ok_or_else(|| io::Error::other(format!("no HTTP answer: {raw:?}")))?;
        let mut lines = head.lines();
        let status = lines
            .next()
            .and_then(|line| line.split(' ').nth(1))
            .and_then(|code| code.parse().ok())
            .unwrap();
        let headers = lines
            .filter_map(|line| line.split_once(':'))
            .map(|(name, value)| (name.to_ascii_lowercase(), value.trim().to_string()))
            .collect();
        let body = if body.is_empty() {
            Value::Null
        } else {
            serde_json::from_str(body).unwrap()
        };
        Ok(Self {
            status,
            headers,
            body,
        })
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(header, _)| header == name)
            .map(|(_, value)| value.as_str())
    }
}

/// The test trusts any server certificate; the service's own checks are under test.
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
        verify_tls12_signature(
            message,
            certificate,
            signature,
            &self.0.signature_verification_algorithms,
        )
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        certificate: &CertificateDer<'_>,
        signature: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls13_signature(
            message,
            certificate,
            signature,
            &self.0.signature_verification_algorithms,
        )
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.0.signature_verification_algorithms.supported_schemes()
    }
}

#[allow(deprecated)]
fn ring_provider() -> CryptoProvider {
    rustls::crypto::ring::default_provider()
}
