//! The Proton connector process: registers with the runner, gets its IMAP password, then
//! answers mail requests and reports INBOX changes until the runner closes the socket.

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use aio_protocol::envelope::{Envelope, PROTOCOL_VERSION, RUNNER};
use aio_protocol::mail::{CHANGED, MailChanged};
use aio_protocol::process::{ConnectorRegistration, Register};
use conn_proton::config::{Config, read_config};
use conn_proton::error::{Error, log};
use conn_proton::imap::{Extensions, ImapLogin};
use conn_proton::inbox_watch::{INBOX, watch_inbox};
use conn_proton::mail_service::MailService;
use conn_proton::runner_link::{RunnerLink, new_id};
use serde_json::json;

const PROCESS_NAME: &str = "conn-proton";
const SOCKET_VARIABLE: &str = "AIO_SOCKET";
const DATA_VARIABLE: &str = "AIO_DATA";
const REGISTER: &str = "register";
const SECRET_GET: &str = "secret.get";
const PASSWORD_KEY: &str = "imap_password";
/// An event with no addressee goes to every app the connector serves.
const EVERY_APP: &str = "";

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            log(&format!("stopped: {error}"));
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), Error> {
    let socket = environment_path(SOCKET_VARIABLE)?;
    let data_dir = environment_path(DATA_VARIABLE)?;
    let config = read_config(&data_dir)?;
    let (link, mut requests) = RunnerLink::connect(&socket).await?;

    let registration = serde_json::to_value(register_body(&config)).expect("a registration serialises");
    link.request(RUNNER, REGISTER, registration).await.map_err(|error| runner_refused(REGISTER, error))?;
    let login = ImapLogin {
        host: config.host.clone(),
        port: config.port,
        user: config.user.clone(),
        password: imap_password(&link).await?,
    };
    let service = Arc::new(MailService::open(config.account.clone(), login.clone(), Extensions { condstore: true, qresync: true }, &data_dir)?);
    tokio::spawn(watch_inbox(login, inbox_changed_sender(link.clone(), config.account)));

    while let Some(request) = requests.recv().await {
        let (service, link) = (service.clone(), link.clone());
        tokio::spawn(async move {
            let outcome = service.handle(&request).await;
            link.send(Envelope::response(new_id(), &request, outcome));
        });
    }
    Ok(())
}

fn register_body(config: &Config) -> Register {
    Register {
        name: PROCESS_NAME.into(),
        version: env!("CARGO_PKG_VERSION").into(),
        protocol: PROTOCOL_VERSION,
        app: None,
        connector: Some(ConnectorRegistration { accounts: vec![config.account.clone()] }),
    }
}

async fn imap_password(link: &RunnerLink) -> Result<String, Error> {
    let answer = link
        .request(RUNNER, SECRET_GET, json!({ "key": PASSWORD_KEY }))
        .await
        .map_err(|error| runner_refused(SECRET_GET, error))?;
    answer["value"]
        .as_str()
        .map(Into::into)
        .ok_or_else(|| Error::Invalid(format!("the runner's {SECRET_GET} answer has no string value")))
}

fn inbox_changed_sender(link: RunnerLink, account: String) -> impl Fn() {
    move || {
        let changed = MailChanged { account: account.clone(), folder: INBOX.into() };
        let body = serde_json::to_value(changed).expect("an event serialises");
        link.send(Envelope::event(new_id(), EVERY_APP, CHANGED, body));
    }
}

fn runner_refused(what: &str, error: aio_protocol::envelope::EnvelopeError) -> Error {
    Error::Invalid(format!("the runner refused {what}: {}", error.message))
}

fn environment_path(variable: &str) -> Result<PathBuf, Error> {
    std::env::var_os(variable)
        .map(PathBuf::from)
        .ok_or_else(|| Error::Invalid(format!("{variable} is not set")))
}
