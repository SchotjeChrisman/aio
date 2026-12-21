//! The connector against the Dovecot fixture (dev/dovecot/run.sh). Run with
//! `AIO_TEST_IMAP=127.0.0.1:1143 cargo test -p conn-proton --features test-faults -- --ignored`
//! (in the rust container with `--network host`). With `AIO_TEST_IMAP_CERT` naming the
//! server's certificate (PEM), every connection uses STARTTLS pinned to it, as with Bridge.

use std::path::{Path, PathBuf};
use std::time::Duration;

use aio_protocol::link::ActionStatus;
use aio_protocol::mail::{FlagRequest, FoldersRequest, MailHeader, MessageRequest, SyncChanges, SyncRequest};
use conn_proton::imap::{self, Extensions, ImapLogin, Session};
use conn_proton::inbox_watch::{INBOX, watch_inbox};
use conn_proton::mail_service::MailService;
use conn_proton::pinned_tls::PinnedCertificate;
use tokio::sync::mpsc;

const SERVER_VARIABLE: &str = "AIO_TEST_IMAP";
const CERTIFICATE_VARIABLE: &str = "AIO_TEST_IMAP_CERT";
const ACCOUNT: &str = "fixture@example.org";
const ALL_EXTENSIONS: Extensions = Extensions { condstore: true, qresync: true };
const WAIT: Duration = Duration::from_secs(15);
const NEEDS_FIXTURE: &str = "needs the Dovecot fixture: set AIO_TEST_IMAP and run with --ignored";

fn state_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../dev/state")
}

fn login() -> ImapLogin {
    let server = std::env::var(SERVER_VARIABLE).unwrap_or_else(|_| panic!("{NEEDS_FIXTURE}"));
    let (host, port) = server.rsplit_once(':').expect("AIO_TEST_IMAP is host:port");
    let password = std::fs::read_to_string(state_dir().join("imap_password")).expect("dev/state/imap_password");
    let tls = std::env::var_os(CERTIFICATE_VARIABLE).map(|path| {
        let pem = std::fs::read(&path).expect("the certificate in AIO_TEST_IMAP_CERT");
        PinnedCertificate::from_pem(&pem).unwrap().client_config()
    });
    ImapLogin {
        host: host.into(),
        port: port.parse().expect("a port"),
        user: "fixture".into(),
        password: password.trim().into(),
        tls,
    }
}

/// A data folder for one test, removed when dropped.
struct DataDir(PathBuf);

impl DataDir {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("conn-proton-it-{}", uuid::Uuid::now_v7()));
        std::fs::create_dir_all(&path).unwrap();
        DataDir(path)
    }
}

impl Drop for DataDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn service(data: &DataDir, allowed: Extensions) -> MailService {
    MailService::open(ACCOUNT.into(), login(), allowed, &data.0).unwrap()
}

/// A raw session for changing the mailbox behind the connector's back.
async fn raw() -> Session {
    let mut session = imap::connect(&login()).await.unwrap();
    imap::enable_extensions(&mut session, Extensions::NONE).await.unwrap();
    session
}

fn unique_name(prefix: &str) -> String {
    format!("{prefix}{}", &uuid::Uuid::now_v7().simple().to_string()[20..])
}

fn mail(subject: &str) -> String {
    let message_id = unique_name("test-");
    format!(
        "From: Test Sender <sender@example.org>\r\nTo: fixture@example.org\r\nSubject: {subject}\r\n\
Date: Mon, 14 Dec 2026 10:00:00 +0000\r\nMessage-ID: <{message_id}@example.org>\r\n\r\nBody of {subject}.\r\n"
    )
}

/// A folder of its own for one test, deleted at the end.
async fn test_folder(session: &mut Session) -> String {
    let folder = unique_name("conn-test-");
    session.create(&folder).await.unwrap();
    folder
}

/// Drops a mail into the folder's Maildir the way a delivery agent does: write in tmp, move to new.
fn drop_into_maildir(folder: Option<&str>, subject: &str) -> PathBuf {
    let root = state_dir().join("maildir");
    let maildir = match folder {
        Some(folder) => root.join(format!(".{folder}")),
        None => root,
    };
    let name = unique_name("dropped-");
    let staged = maildir.join("tmp").join(&name);
    std::fs::write(&staged, mail(subject)).unwrap();
    let delivered = maildir.join("new").join(&name);
    std::fs::rename(&staged, &delivered).unwrap();
    delivered
}

async fn sync(service: &MailService, folder: &str, cursor: Option<&str>) -> SyncChanges {
    let request = SyncRequest { account: ACCOUNT.into(), folder: folder.into(), cursor: cursor.map(Into::into) };
    service.sync(request).await.unwrap()
}

fn by_subject<'a>(headers: &'a [MailHeader], subject: &str) -> &'a MailHeader {
    headers.iter().find(|header| header.subject == subject).unwrap_or_else(|| panic!("no mail {subject:?}"))
}

fn uid_of(id: &str) -> u32 {
    id.split('.').nth(1).unwrap().parse().unwrap()
}

async fn set_seen(session: &mut Session, folder: &str, uid: u32, seen: bool) {
    session.select(folder).await.unwrap();
    imap::store_seen(session, uid, seen).await.unwrap();
}

async fn is_seen(service: &MailService, id: &str) -> bool {
    let request = MessageRequest { account: ACCOUNT.into(), id: id.into() };
    service.message(request).await.unwrap().header.seen
}

#[tokio::test]
#[ignore = "needs the Dovecot fixture: set AIO_TEST_IMAP and run with --ignored"]
async fn first_sync_lists_the_fixture_inbox() {
    let data = DataDir::new();
    let service = service(&data, ALL_EXTENSIONS);
    let folders = service.folders(FoldersRequest { account: ACCOUNT.into() }).await.unwrap();
    assert!(folders.folders.iter().any(|folder| folder == INBOX), "{:?}", folders.folders);

    let changes = sync(&service, INBOX, None).await;
    assert!(!changes.reset);
    assert!(changes.removed.is_empty());
    let market: Vec<_> = changes.changed.iter().filter(|header| header.subject.ends_with("Plans for the winter market")).collect();
    assert_eq!(market.len(), 4, "the thread of four");
    let last = by_subject(&changes.changed, "Re: Plans for the winter market");
    assert!(last.references.contains(&"market.1@example.org".to_string()));
    assert!(by_subject(&changes.changed, "Plans for the winter market").seen);
    assert!(!by_subject(&changes.changed, "Spare keys").seen);
    let keys = by_subject(&changes.changed, "Spare keys");
    assert_eq!(keys.from.address, "pia.holloway@example.org");
    assert_eq!(keys.date, "2026-12-14T17:33:00+01:00");
}

#[tokio::test]
#[ignore = "needs the Dovecot fixture: set AIO_TEST_IMAP and run with --ignored"]
async fn messages_parse_into_text_and_html() {
    let data = DataDir::new();
    let service = service(&data, ALL_EXTENSIONS);
    let changes = sync(&service, INBOX, None).await;
    let open = async |subject: &str| {
        let id = by_subject(&changes.changed, subject).id.clone();
        service.message(MessageRequest { account: ACCOUNT.into(), id }).await.unwrap()
    };

    let letter = open("The Allotment Letter, December").await;
    assert!(letter.html.as_deref().unwrap().contains("<b>clean your tools</b>"));
    assert!(letter.text.contains("clean your tools"), "{:?}", letter.text);
    assert!(!letter.text.contains('<'));

    let recipe = open("The bread recipe").await;
    assert!(recipe.text.starts_with("Here is the recipe"), "{:?}", recipe.text);
    assert_eq!(recipe.html, None);

    let unread = by_subject(&changes.changed, "Spare keys").id.clone();
    open("Spare keys").await;
    assert!(!is_seen(&service, &unread).await, "reading a message does not mark it read");

    let gone = format!("{}.99999.{INBOX}", unread.split('.').next().unwrap());
    let missing = service.message(MessageRequest { account: ACCOUNT.into(), id: gone }).await;
    assert!(matches!(missing, Err(conn_proton::error::Error::NotFound(_))));
}

async fn incremental_sync_sees_flags_new_mail_and_removals(allowed: Extensions) {
    let data = DataDir::new();
    let service = service(&data, allowed);
    let mut session = raw().await;
    let folder = test_folder(&mut session).await;
    session.append(&folder, Some("(\\Seen)"), None, mail("first")).await.unwrap();
    session.append(&folder, None, None, mail("second")).await.unwrap();

    let first = sync(&service, &folder, None).await;
    assert_eq!(first.changed.len(), 2);
    let first_id = by_subject(&first.changed, "first").id.clone();
    let second_id = by_subject(&first.changed, "second").id.clone();

    set_seen(&mut session, &folder, uid_of(&first_id), false).await;
    drop_into_maildir(Some(&folder), "dropped");
    let second = sync(&service, &folder, Some(&first.cursor)).await;
    assert!(!second.reset);
    assert!(second.removed.is_empty());
    let mut subjects: Vec<_> = second.changed.iter().map(|header| header.subject.as_str()).collect();
    subjects.sort();
    assert_eq!(subjects, ["dropped", "first"]);
    assert!(!by_subject(&second.changed, "first").seen);

    session.select(&folder).await.unwrap();
    imap::run_collecting(&mut session, &format!("UID STORE {} +FLAGS.SILENT (\\Deleted)", uid_of(&second_id)), |_| {}).await.unwrap();
    imap::run_collecting(&mut session, "EXPUNGE", |_| {}).await.unwrap();
    let third = sync(&service, &folder, Some(&second.cursor)).await;
    assert_eq!(third.removed, [second_id]);
    assert!(third.changed.is_empty());

    let quiet = sync(&service, &folder, Some(&third.cursor)).await;
    assert!(quiet.changed.is_empty() && quiet.removed.is_empty());
    session.delete(&folder).await.unwrap();
}

#[tokio::test]
#[ignore = "needs the Dovecot fixture: set AIO_TEST_IMAP and run with --ignored"]
async fn incremental_sync_with_qresync() {
    incremental_sync_sees_flags_new_mail_and_removals(ALL_EXTENSIONS).await;
}

#[tokio::test]
#[ignore = "needs the Dovecot fixture: set AIO_TEST_IMAP and run with --ignored"]
async fn incremental_sync_without_extensions_compares_snapshots() {
    incremental_sync_sees_flags_new_mail_and_removals(Extensions::NONE).await;
}

#[tokio::test]
#[ignore = "needs the Dovecot fixture: set AIO_TEST_IMAP and run with --ignored"]
async fn a_rebuilt_folder_resets_the_sync() {
    let data = DataDir::new();
    let mut session = raw().await;
    let folder = test_folder(&mut session).await;
    session.append(&folder, None, None, mail("before")).await.unwrap();
    let before = sync(&service(&data, ALL_EXTENSIONS), &folder, None).await;

    session.delete(&folder).await.unwrap();
    session.create(&folder).await.unwrap();
    session.append(&folder, None, None, mail("after")).await.unwrap();
    // A fresh connection: the server may close one that had the deleted folder selected.
    let after = sync(&service(&data, ALL_EXTENSIONS), &folder, Some(&before.cursor)).await;
    assert!(after.reset);
    assert_eq!(after.changed.len(), 1);
    assert_eq!(after.changed[0].subject, "after");
    assert_ne!(after.changed[0].id.split('.').next(), before.changed[0].id.split('.').next(), "a new UIDVALIDITY");
    session.delete(&folder).await.unwrap();
}

#[tokio::test]
#[ignore = "needs the Dovecot fixture: set AIO_TEST_IMAP and run with --ignored"]
async fn a_repeated_flag_action_stores_once() {
    let data = DataDir::new();
    let service = service(&data, ALL_EXTENSIONS);
    let mut session = raw().await;
    let folder = test_folder(&mut session).await;
    session.append(&folder, None, None, mail("flag me")).await.unwrap();
    let id = sync(&service, &folder, None).await.changed[0].id.clone();

    let request = FlagRequest { account: ACCOUNT.into(), action: unique_name("action-"), id: id.clone(), seen: true };
    assert_eq!(service.flag(request.clone()).await.unwrap().status, ActionStatus::Done);
    assert!(is_seen(&service, &id).await);

    set_seen(&mut session, &folder, uid_of(&id), false).await;
    assert_eq!(service.flag(request).await.unwrap().status, ActionStatus::Done, "the stored result");
    assert!(!is_seen(&service, &id).await, "the repeat did not STORE again");
    session.delete(&folder).await.unwrap();
}

#[tokio::test]
#[ignore = "needs the Dovecot fixture: set AIO_TEST_IMAP and run with --ignored"]
async fn idle_reports_a_new_inbox_mail_and_a_flag_change() {
    let (changed, mut changes) = mpsc::unbounded_channel();
    let watcher = tokio::spawn(watch_inbox(login(), move || {
        let _ = changed.send(());
    }));
    tokio::time::timeout(WAIT, changes.recv()).await.expect("IDLE started").unwrap();

    let subject = unique_name("idle-");
    drop_into_maildir(None, &subject);
    tokio::time::timeout(WAIT, changes.recv()).await.expect("a mail.changed after the drop").unwrap();

    let data = DataDir::new();
    let service = service(&data, ALL_EXTENSIONS);
    let dropped = sync(&service, INBOX, None).await.changed.into_iter().find(|header| header.subject == subject).unwrap();
    let mut session = raw().await;
    set_seen(&mut session, INBOX, uid_of(&dropped.id), true).await;
    tokio::time::timeout(WAIT, changes.recv()).await.expect("a mail.changed after the flag change").unwrap();
    watcher.abort();

    imap::run_collecting(&mut session, &format!("UID STORE {} +FLAGS.SILENT (\\Deleted)", uid_of(&dropped.id)), |_| {}).await.unwrap();
    imap::run_collecting(&mut session, &format!("UID EXPUNGE {}", uid_of(&dropped.id)), |_| {}).await.unwrap();
}

/// Applied once across a crash (SPEC 7.2): needs the `test-faults` build of the binary.
#[cfg(feature = "test-faults")]
mod after_send_fault {
    use std::process::Stdio;

    use aio_protocol::envelope::{Envelope, EnvelopeKind};
    use serde_json::{Value, json};
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    use tokio::net::UnixListener;

    use super::*;

    /// The connector binary against a runner played by the test, one connection.
    struct FakeRunner {
        lines: tokio::io::Lines<BufReader<tokio::net::unix::OwnedReadHalf>>,
        writing: tokio::net::unix::OwnedWriteHalf,
    }

    impl FakeRunner {
        /// Starts the connector with `fault` and answers its register and secret.get.
        async fn start(data: &DataDir, fault: Option<&str>) -> (FakeRunner, tokio::process::Child) {
            let socket = data.0.join(format!("{}.sock", unique_name("runner-")));
            let listener = UnixListener::bind(&socket).unwrap();
            let mut command = tokio::process::Command::new(env!("CARGO_BIN_EXE_conn-proton"));
            command.env("AIO_SOCKET", &socket).env("AIO_DATA", &data.0).stdin(Stdio::null()).kill_on_drop(true);
            if let Some(fault) = fault {
                command.env("AIO_FAULT", fault);
            }
            let child = command.spawn().unwrap();
            let (stream, _) = tokio::time::timeout(WAIT, listener.accept()).await.expect("the connector connects").unwrap();
            let (reading, writing) = stream.into_split();
            let mut runner = FakeRunner { lines: BufReader::new(reading).lines(), writing };

            let register = runner.next_request().await;
            assert_eq!(register.message, "register");
            assert_eq!(register.body.as_ref().unwrap()["connector"]["accounts"], json!([ACCOUNT]));
            runner.answer(&register, json!({})).await;
            let secret = runner.next_request().await;
            assert_eq!(secret.message, "secret.get");
            assert_eq!(secret.body.as_ref().unwrap()["key"], "imap_password");
            runner.answer(&secret, json!({ "value": login().password })).await;
            (runner, child)
        }

        async fn next_request(&mut self) -> Envelope {
            loop {
                let line = tokio::time::timeout(WAIT, self.lines.next_line()).await.expect("a line").unwrap().expect("an open socket");
                let envelope: Envelope = serde_json::from_str(&line).unwrap();
                if envelope.kind != EnvelopeKind::Event {
                    return envelope;
                }
            }
        }

        async fn answer(&mut self, request: &Envelope, body: Value) {
            self.send(Envelope::response(unique_name("answer-"), request, Ok(body))).await;
        }

        async fn send(&mut self, envelope: Envelope) {
            let mut line = serde_json::to_vec(&envelope).unwrap();
            line.push(b'\n');
            self.writing.write_all(&line).await.unwrap();
        }

        async fn flag(&mut self, request: &FlagRequest) -> Option<Envelope> {
            let envelope = Envelope::request(unique_name("request-"), "conn-proton", "mail.flag", serde_json::to_value(request).unwrap());
            self.send(envelope).await;
            let line = tokio::time::timeout(WAIT, async {
                loop {
                    let line = self.lines.next_line().await.unwrap()?;
                    let envelope: Envelope = serde_json::from_str(&line).unwrap();
                    if envelope.kind == EnvelopeKind::Response {
                        return Some(envelope);
                    }
                }
            });
            line.await.expect("an answer or the end of the socket")
        }
    }

    #[tokio::test]
    #[ignore = "needs the Dovecot fixture: set AIO_TEST_IMAP and run with --ignored"]
    async fn a_crash_after_the_store_answers_unknown_on_repeat() {
        let data = DataDir::new();
        let login = login();
        let config = json!({ "account": ACCOUNT, "host": login.host, "port": login.port, "user": login.user });
        std::fs::write(data.0.join("config.json"), config.to_string()).unwrap();
        let mut session = raw().await;
        let folder = test_folder(&mut session).await;
        session.append(&folder, None, None, mail("crash")).await.unwrap();
        let probe = DataDir::new();
        let checker = service(&probe, ALL_EXTENSIONS);
        let id = sync(&checker, &folder, None).await.changed[0].id.clone();
        let request = FlagRequest { account: ACCOUNT.into(), action: unique_name("action-"), id: id.clone(), seen: true };

        let (mut runner, mut child) = FakeRunner::start(&data, Some("after_send")).await;
        assert_eq!(runner.flag(&request).await, None, "the connector exits before answering");
        assert_eq!(child.wait().await.unwrap().code(), Some(70));
        assert!(is_seen(&checker, &id).await, "the STORE reached the server");

        set_seen(&mut session, &folder, uid_of(&id), false).await;
        let (mut runner, _child) = FakeRunner::start(&data, None).await;
        let answer = runner.flag(&request).await.expect("an answer");
        assert_eq!(answer.body.unwrap()["status"], "unknown");
        assert!(!is_seen(&checker, &id).await, "the repeat did not STORE again");
        session.delete(&folder).await.unwrap();
    }
}
