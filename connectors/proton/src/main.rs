//! The Proton connector process: registers with the runner, opens the account (signing in
//! through Bridge if no IMAP password is kept yet), then answers the app's requests and
//! reports INBOX changes until the runner closes the socket.

use std::path::PathBuf;
use std::process::ExitCode;

use aio_protocol::envelope::{Envelope, PROTOCOL_VERSION, RUNNER};
use aio_protocol::process::{ConnectorRegistration, Register};
use conn_proton::account::{Account, runner_refused};
use conn_proton::config::{Config, read_config};
use conn_proton::error::{Error, log};
use conn_proton::runner_link::{RunnerLink, new_id};

const PROCESS_NAME: &str = "conn-proton";
const SOCKET_VARIABLE: &str = "AIO_SOCKET";
const DATA_VARIABLE: &str = "AIO_DATA";
const REGISTER: &str = "register";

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
    let account = Account::new(config, data_dir, link.clone());
    account.start().await?;

    while let Some(request) = requests.recv().await {
        let (account, link) = (account.clone(), link.clone());
        tokio::spawn(async move {
            let outcome = account.handle(&request).await;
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

fn environment_path(variable: &str) -> Result<PathBuf, Error> {
    std::env::var_os(variable)
        .map(PathBuf::from)
        .ok_or_else(|| Error::Invalid(format!("{variable} is not set")))
}
