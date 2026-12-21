//! `mail.send` against a fake SMTP server played by the test: STARTTLS pinned as with
//! Bridge, delivery, rejection, and applied once (SPEC 7.2, test 5 of SPEC 11 for the
//! connector). The crash between the server's 250 and `done` needs the `test-faults` build:
//! `cargo test -p conn-proton --features test-faults --test send_fake_smtp`.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use aio_protocol::link::ActionStatus;
use aio_protocol::mail::{ChangeResult, DraftAddress, MailDraft, SendRequest};
use conn_proton::error::Error;
use conn_proton::imap::{Extensions, ImapLogin};
use conn_proton::mail_service::{MailService, Sending};
use conn_proton::pinned_tls::PinnedCertificate;
use conn_proton::smtp::SmtpLogin;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;

const ACCOUNT: &str = "me@example.org";
const USER: &str = "me@example.org";
const PASSWORD: &str = "bridge-password";
/// A recipient the fake server refuses with 550.
const REFUSED: &str = "nobody@example.org";
const WAIT: Duration = Duration::from_secs(15);

/// One mail the fake server accepted.
#[derive(Clone, Debug)]
struct Delivery {
    from: String,
    recipients: Vec<String>,
    data: String,
}

#[derive(Clone, Copy, PartialEq)]
enum Behaviour {
    Accept,
    /// Takes the whole message, then drops the connection without answering it.
    DropAfterData,
}

/// A fake SMTP server on 127.0.0.1: STARTTLS with its own certificate when it has one,
/// AUTH PLAIN after it, and every accepted mail recorded.
struct FakeSmtp {
    port: u16,
    certificate_pem: String,
    deliveries: Arc<Mutex<Vec<Delivery>>>,
    server: tokio::task::JoinHandle<()>,
}

impl FakeSmtp {
    async fn start(with_tls: bool, behaviour: Behaviour) -> FakeSmtp {
        let key = rcgen::KeyPair::generate().unwrap();
        let mut params = rcgen::CertificateParams::new(vec!["127.0.0.1".to_string()]).unwrap();
        // As Bridge's certificates are: self-signed and marked as a CA.
        params.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Unconstrained);
        let certificate = params.self_signed(&key).unwrap();
        let acceptor = with_tls.then(|| acceptor(certificate.der().clone(), key.serialize_der()));
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let deliveries = Arc::new(Mutex::new(Vec::new()));
        let recorded = deliveries.clone();
        let server = tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                let (acceptor, recorded) = (acceptor.clone(), recorded.clone());
                tokio::spawn(async move { serve(stream, acceptor, behaviour, recorded).await });
            }
        });
        FakeSmtp {
            port,
            certificate_pem: certificate.pem(),
            deliveries,
            server,
        }
    }

    fn deliveries(&self) -> Vec<Delivery> {
        self.deliveries.lock().unwrap().clone()
    }
}

impl Drop for FakeSmtp {
    fn drop(&mut self) {
        self.server.abort();
    }
}

fn acceptor(certificate: CertificateDer<'static>, key: Vec<u8>) -> TlsAcceptor {
    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let config = rustls::ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(
            vec![certificate],
            PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key)),
        )
        .unwrap();
    TlsAcceptor::from(Arc::new(config))
}

async fn serve(
    stream: tokio::net::TcpStream,
    acceptor: Option<TlsAcceptor>,
    behaviour: Behaviour,
    deliveries: Arc<Mutex<Vec<Delivery>>>,
) {
    let mut plain = BufReader::new(stream);
    plain
        .get_mut()
        .write_all(b"220 fake smtp\r\n")
        .await
        .unwrap();
    let Some(acceptor) = acceptor else {
        let _ = session(plain, false, behaviour, &deliveries).await;
        return;
    };
    // Before TLS: EHLO offers only STARTTLS.
    loop {
        let Some(line) = read_line(&mut plain).await else {
            return;
        };
        let reply: &[u8] = match verb(&line).as_str() {
            "EHLO" => b"250-fake\r\n250 STARTTLS\r\n",
            "STARTTLS" => {
                plain
                    .get_mut()
                    .write_all(b"220 go ahead\r\n")
                    .await
                    .unwrap();
                break;
            }
            _ => b"530 STARTTLS first\r\n",
        };
        plain.get_mut().write_all(reply).await.unwrap();
    }
    let Ok(secured) = acceptor.accept(plain.into_inner()).await else {
        return;
    };
    let _ = session(BufReader::new(secured), true, behaviour, &deliveries).await;
}

/// The SMTP conversation after the greeting (and after STARTTLS, when `secured`).
async fn session<S: AsyncRead + AsyncWrite + Unpin>(
    mut stream: BufReader<S>,
    secured: bool,
    behaviour: Behaviour,
    deliveries: &Mutex<Vec<Delivery>>,
) -> Option<()> {
    let mut from = String::new();
    let mut recipients = Vec::new();
    loop {
        let line = read_line(&mut stream).await?;
        let reply = match verb(&line).as_str() {
            "EHLO" if secured => "250-fake\r\n250 AUTH PLAIN\r\n".to_string(),
            "EHLO" => "250 fake\r\n".to_string(),
            "AUTH" => {
                let expected = base64_plain(USER, PASSWORD);
                if line.ends_with(&expected) {
                    "235 ok\r\n"
                } else {
                    "535 wrong\r\n"
                }
                .to_string()
            }
            "MAIL" => {
                from = address_in(&line);
                "250 ok\r\n".to_string()
            }
            "RCPT" if address_in(&line) == REFUSED => "550 5.1.1 no such user\r\n".to_string(),
            "RCPT" => {
                recipients.push(address_in(&line));
                "250 ok\r\n".to_string()
            }
            "DATA" => {
                stream.get_mut().write_all(b"354 go on\r\n").await.ok()?;
                let mut data = String::new();
                loop {
                    let line = read_line(&mut stream).await?;
                    if line == "." {
                        break;
                    }
                    data.push_str(&line);
                    data.push('\n');
                }
                let delivery = Delivery {
                    from: from.clone(),
                    recipients: std::mem::take(&mut recipients),
                    data,
                };
                deliveries.lock().unwrap().push(delivery);
                if behaviour == Behaviour::DropAfterData {
                    return None;
                }
                "250 queued\r\n".to_string()
            }
            "QUIT" => {
                stream.get_mut().write_all(b"221 bye\r\n").await.ok()?;
                return Some(());
            }
            _ => "502 not here\r\n".to_string(),
        };
        stream.get_mut().write_all(reply.as_bytes()).await.ok()?;
    }
}

async fn read_line<S: AsyncRead + Unpin>(stream: &mut BufReader<S>) -> Option<String> {
    let mut line = String::new();
    if stream.read_line(&mut line).await.ok()? == 0 {
        return None;
    }
    Some(line.trim_end_matches(['\r', '\n']).to_string())
}

fn verb(line: &str) -> String {
    line.split([' ', ':'])
        .next()
        .unwrap_or_default()
        .to_ascii_uppercase()
}

fn address_in(line: &str) -> String {
    line.split_once('<')
        .and_then(|(_, rest)| rest.split_once('>'))
        .map(|(address, _)| address.to_string())
        .unwrap_or_default()
}

fn base64_plain(user: &str, password: &str) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let bytes = format!("\0{user}\0{password}").into_bytes();
    let mut encoded = String::new();
    for chunk in bytes.chunks(3) {
        let group = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let number = u32::from(group[0]) << 16 | u32::from(group[1]) << 8 | u32::from(group[2]);
        for index in 0..4 {
            if index <= chunk.len() {
                encoded.push(ALPHABET[(number >> (18 - 6 * index) & 63) as usize] as char);
            } else {
                encoded.push('=');
            }
        }
    }
    encoded
}

/// A data folder for one test, removed when dropped.
struct DataDir(std::path::PathBuf);

impl DataDir {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("conn-proton-send-{}", uuid::Uuid::now_v7()));
        std::fs::create_dir_all(&path).unwrap();
        DataDir(path)
    }
}

impl Drop for DataDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The mail service of a connector whose SMTP is `smtp`, pinned to `pinned` (PEM) if given.
fn service(data: &DataDir, smtp: &FakeSmtp, pinned: Option<&str>) -> MailService {
    let tls = pinned.map(|pem| {
        PinnedCertificate::from_pem(pem.as_bytes())
            .unwrap()
            .client_config()
    });
    let imap = ImapLogin {
        host: "127.0.0.1".into(),
        port: 9,
        user: USER.into(),
        password: PASSWORD.into(),
        tls: None,
    };
    let login = SmtpLogin {
        host: "127.0.0.1".into(),
        port: smtp.port,
        user: USER.into(),
        password: PASSWORD.into(),
        tls,
    };
    MailService::open(ACCOUNT.into(), imap, Extensions::NONE, &data.0)
        .unwrap()
        .with_sending(Sending {
            login,
            from: ACCOUNT.into(),
        })
}

fn person(address: &str) -> DraftAddress {
    DraftAddress {
        name: None,
        address: address.into(),
    }
}

fn send_request(action: &str, to: &str) -> SendRequest {
    SendRequest {
        account: ACCOUNT.into(),
        action: action.into(),
        message_id: format!("{action}@example.org"),
        draft: MailDraft {
            to: vec![person(to)],
            cc: Vec::new(),
            bcc: vec![person("hidden@example.org")],
            subject: "Re: Plans".into(),
            text: "See you at ten.".into(),
            in_reply_to: Some("first@example.org".into()),
            references: vec!["first@example.org".into()],
        },
    }
}

async fn send(service: &MailService, request: SendRequest) -> Result<ChangeResult, Error> {
    tokio::time::timeout(WAIT, service.send(request))
        .await
        .expect("an answer in time")
}

#[tokio::test]
async fn a_draft_goes_out_once_over_pinned_starttls_and_a_repeated_id_gets_the_stored_result() {
    let smtp = FakeSmtp::start(true, Behaviour::Accept).await;
    let data = DataDir::new();
    let service = service(&data, &smtp, Some(&smtp.certificate_pem));

    let first = send(&service, send_request("0193a-send", "ada@example.org"))
        .await
        .unwrap();
    assert_eq!(first, ChangeResult::of(ActionStatus::Done));
    let again = send(&service, send_request("0193a-send", "ada@example.org"))
        .await
        .unwrap();
    assert_eq!(again, first);

    let deliveries = smtp.deliveries();
    assert_eq!(deliveries.len(), 1, "one delivery for one id");
    assert_eq!(deliveries[0].from, ACCOUNT);
    assert_eq!(
        deliveries[0].recipients,
        ["ada@example.org", "hidden@example.org"]
    );
    assert!(
        deliveries[0].data.contains("Subject: Re: Plans\n"),
        "{}",
        deliveries[0].data
    );
    assert!(
        deliveries[0]
            .data
            .contains("Message-ID: <0193a-send@example.org>\n"),
        "{}",
        deliveries[0].data
    );
    assert!(
        deliveries[0]
            .data
            .contains("In-Reply-To: <first@example.org>\n"),
        "{}",
        deliveries[0].data
    );
    assert!(
        !deliveries[0].data.contains("hidden@example.org"),
        "Bcc is not in the message"
    );
}

#[tokio::test]
async fn two_sends_of_one_id_at_once_deliver_once() {
    let smtp = FakeSmtp::start(true, Behaviour::Accept).await;
    let data = DataDir::new();
    let service = service(&data, &smtp, Some(&smtp.certificate_pem));
    let (first, second) = tokio::join!(
        send(&service, send_request("0193b-send", "ada@example.org")),
        send(&service, send_request("0193b-send", "ada@example.org")),
    );
    let statuses = [first.unwrap().status, second.unwrap().status];
    assert!(statuses.contains(&ActionStatus::Done), "{statuses:?}");
    assert_eq!(smtp.deliveries().len(), 1);
}

#[tokio::test]
async fn a_server_with_another_certificate_gets_nothing_and_the_id_may_try_again() {
    let smtp = FakeSmtp::start(true, Behaviour::Accept).await;
    let impostor = FakeSmtp::start(true, Behaviour::Accept).await;
    let data = DataDir::new();
    let pinned_elsewhere = service(&data, &smtp, Some(&impostor.certificate_pem));
    let refused = send(
        &pinned_elsewhere,
        send_request("0193c-send", "ada@example.org"),
    )
    .await;
    assert!(matches!(refused, Err(Error::Io(_))), "{refused:?}");
    assert!(smtp.deliveries().is_empty());

    let pinned_right = service(&data, &smtp, Some(&smtp.certificate_pem));
    let sent = send(&pinned_right, send_request("0193c-send", "ada@example.org"))
        .await
        .unwrap();
    assert_eq!(
        sent.status,
        ActionStatus::Done,
        "nothing was started, so the id goes out now"
    );
    assert_eq!(smtp.deliveries().len(), 1);
}

#[tokio::test]
async fn a_refused_recipient_fails_with_the_server_reason_and_stays_failed() {
    let smtp = FakeSmtp::start(true, Behaviour::Accept).await;
    let data = DataDir::new();
    let service = service(&data, &smtp, Some(&smtp.certificate_pem));
    let failed = send(&service, send_request("0193d-send", REFUSED))
        .await
        .unwrap();
    assert_eq!(failed.status, ActionStatus::Failed);
    assert!(
        failed
            .reason
            .as_deref()
            .unwrap_or_default()
            .contains("no such user"),
        "{failed:?}"
    );
    assert_eq!(
        send(&service, send_request("0193d-send", REFUSED))
            .await
            .unwrap(),
        failed
    );
    assert!(smtp.deliveries().is_empty());
}

#[tokio::test]
async fn a_connection_lost_after_the_message_is_unknown_and_never_sent_again() {
    let smtp = FakeSmtp::start(true, Behaviour::DropAfterData).await;
    let data = DataDir::new();
    let service = service(&data, &smtp, Some(&smtp.certificate_pem));
    let unsure = send(&service, send_request("0193e-send", "ada@example.org"))
        .await
        .unwrap();
    assert_eq!(unsure.status, ActionStatus::Unknown);
    assert_eq!(
        send(&service, send_request("0193e-send", "ada@example.org"))
            .await
            .unwrap()
            .status,
        ActionStatus::Unknown
    );
    assert_eq!(smtp.deliveries().len(), 1, "the repeat did not send again");
}

#[tokio::test]
async fn a_recipient_that_is_not_an_address_is_invalid_and_nothing_is_sent() {
    let smtp = FakeSmtp::start(false, Behaviour::Accept).await;
    let data = DataDir::new();
    let service = service(&data, &smtp, None);
    let refused = send(&service, send_request("0193f-send", "not an address")).await;
    assert!(matches!(refused, Err(Error::Invalid(_))), "{refused:?}");
    assert!(smtp.deliveries().is_empty());
}

#[tokio::test]
async fn plain_smtp_without_auth_delivers_for_the_development_stand_in() {
    let smtp = FakeSmtp::start(false, Behaviour::Accept).await;
    let data = DataDir::new();
    let service = service(&data, &smtp, None);
    assert_eq!(
        send(&service, send_request("0193g-send", "ada@example.org"))
            .await
            .unwrap()
            .status,
        ActionStatus::Done
    );
    assert_eq!(smtp.deliveries().len(), 1);
}

/// The connector binary exits between the server's 250 and `done` (SPEC 7.2): started
/// again, it answers the same id `unknown` and sends nothing more.
#[cfg(feature = "test-faults")]
mod after_send_fault {
    use std::process::Stdio;

    use aio_protocol::envelope::{Envelope, EnvelopeKind};
    use serde_json::{Value, json};
    use tokio::net::UnixListener;

    use super::*;

    struct FakeRunner {
        lines: tokio::io::Lines<BufReader<tokio::net::unix::OwnedReadHalf>>,
        writing: tokio::net::unix::OwnedWriteHalf,
    }

    impl FakeRunner {
        /// Starts the connector with `fault`, answers its register and gives it the password.
        async fn start(data: &DataDir, fault: Option<&str>) -> (FakeRunner, tokio::process::Child) {
            let socket = data
                .0
                .join(format!("runner-{}.sock", uuid::Uuid::now_v7().simple()));
            let listener = UnixListener::bind(&socket).unwrap();
            let mut command = tokio::process::Command::new(env!("CARGO_BIN_EXE_conn-proton"));
            command
                .env("AIO_SOCKET", &socket)
                .env("AIO_DATA", &data.0)
                .stdin(Stdio::null())
                .kill_on_drop(true);
            if let Some(fault) = fault {
                command.env("AIO_FAULT", fault);
            }
            let child = command.spawn().unwrap();
            let (stream, _) = tokio::time::timeout(WAIT, listener.accept())
                .await
                .expect("the connector connects")
                .unwrap();
            let (reading, writing) = stream.into_split();
            let mut runner = FakeRunner {
                lines: BufReader::new(reading).lines(),
                writing,
            };
            let register = runner.next(EnvelopeKind::Request).await.expect("register");
            runner.answer(&register, json!({})).await;
            let secret = runner
                .next(EnvelopeKind::Request)
                .await
                .expect("secret.get");
            assert_eq!(secret.message, "secret.get");
            runner.answer(&secret, json!({ "value": PASSWORD })).await;
            (runner, child)
        }

        async fn next(&mut self, kind: EnvelopeKind) -> Option<Envelope> {
            loop {
                let line = tokio::time::timeout(WAIT, self.lines.next_line())
                    .await
                    .expect("a line")
                    .unwrap()?;
                let envelope: Envelope = serde_json::from_str(&line).unwrap();
                if envelope.kind == kind {
                    return Some(envelope);
                }
            }
        }

        async fn answer(&mut self, request: &Envelope, body: Value) {
            self.write(Envelope::response(
                uuid::Uuid::now_v7().to_string(),
                request,
                Ok(body),
            ))
            .await;
        }

        async fn write(&mut self, envelope: Envelope) {
            let mut line = serde_json::to_vec(&envelope).unwrap();
            line.push(b'\n');
            self.writing.write_all(&line).await.unwrap();
        }

        /// The connector's answer, or `None` when it closed the socket first.
        async fn send(&mut self, request: &SendRequest) -> Option<Envelope> {
            let body = serde_json::to_value(request).unwrap();
            self.write(Envelope::request(
                uuid::Uuid::now_v7().to_string(),
                "conn-proton",
                "mail.send",
                body,
            ))
            .await;
            self.next(EnvelopeKind::Response).await
        }
    }

    #[tokio::test]
    async fn a_crash_after_the_server_took_the_mail_answers_unknown_on_repeat() {
        let smtp = FakeSmtp::start(false, Behaviour::Accept).await;
        let data = DataDir::new();
        // No IMAP server listens on port 9: the inbox watch fails quietly, sending works.
        let config = json!({ "account": ACCOUNT, "host": "127.0.0.1", "port": 9, "user": USER, "smtp_port": smtp.port });
        std::fs::write(data.0.join("config.json"), config.to_string()).unwrap();
        let request = send_request("0193h-send", "ada@example.org");

        let (mut runner, mut child) = FakeRunner::start(&data, Some("after_send")).await;
        assert!(
            runner.send(&request).await.is_none(),
            "the connector exits before answering"
        );
        assert_eq!(child.wait().await.unwrap().code(), Some(70));
        assert_eq!(smtp.deliveries().len(), 1, "the server took the mail");

        let (mut runner, _child) = FakeRunner::start(&data, None).await;
        let answer = runner.send(&request).await.expect("an answer");
        assert_eq!(answer.body.unwrap()["status"], "unknown");
        assert_eq!(smtp.deliveries().len(), 1, "the repeat did not send again");
    }
}
