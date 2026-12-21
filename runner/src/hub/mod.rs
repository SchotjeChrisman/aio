//! The hub owns the runner's state and handles every input in order, one at a time: process
//! lines, client messages, process starts and stops, and expired requests. Keeping one
//! owner keeps the order per process (an app's `screen.update` reaches a client before the
//! `result` it sent after it) and needs no locks.

mod actions;
mod clients;
mod needs_user;
mod processes;
mod routing;

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use aio_protocol::envelope::Envelope;
use aio_protocol::link::{AppEntry, ClientMessage, RunnerMessage};
use aio_protocol::process::{Manifest, Register};
use tokio::sync::mpsc;

use crate::BoxError;
use crate::action_store::ActionStore;
use crate::client_link::ConnectionId;
use crate::readiness::Readiness;
use crate::screens::ScreenTable;

use self::actions::ActionsInFlight;
use self::needs_user::WaitingSteps;
use self::routing::{PendingKey, PendingRequest};

#[derive(Debug)]
pub enum HubInput {
    ProcessConnected { name: String, generation: u64, manifest: Manifest, outbox: mpsc::Sender<Envelope> },
    ProcessStopped { name: String, generation: u64 },
    /// Its folder was removed.
    ProcessRemoved { name: String },
    FromProcess { name: String, generation: u64, envelope: Envelope },
    ClientConnected { connection: ConnectionId, outbox: mpsc::Sender<RunnerMessage> },
    FromClient { connection: ConnectionId, message: ClientMessage },
    ClientDisconnected { connection: ConnectionId },
    RequestExpired(PendingKey),
    /// The supervisor started these processes at launch; `run/ready` waits for them.
    ProcessesStarted { names: Vec<String> },
    RegistrationDeadline,
}

pub struct Hub {
    /// For timers that come back as [`HubInput::RequestExpired`].
    inputs: mpsc::Sender<HubInput>,
    keychain_file: PathBuf,
    /// `run/ready`, written once [`Readiness`] says so.
    ready_file: PathBuf,
    readiness: Readiness,
    processes: HashMap<String, ProcessEntry>,
    clients: HashMap<ConnectionId, ClientEntry>,
    pending: HashMap<PendingKey, PendingRequest>,
    screens: ScreenTable,
    actions: ActionsInFlight,
    needs_user: WaitingSteps,
    /// The apps last sent to clients, to send them again only on a change.
    last_apps: Vec<AppEntry>,
}

struct ProcessEntry {
    manifest: Manifest,
    /// None while the process is down.
    link: Option<ProcessLink>,
    /// The last registration, kept while the process restarts so the drawer keeps the app.
    registration: Option<Register>,
}

struct ProcessLink {
    generation: u64,
    outbox: mpsc::Sender<Envelope>,
    /// Registered since this start.
    registered: bool,
}

struct ClientEntry {
    outbox: mpsc::Sender<RunnerMessage>,
    greeted: bool,
}

impl Hub {
    pub fn new(
        store: ActionStore,
        keychain_file: PathBuf,
        ready_file: PathBuf,
        inputs: mpsc::Sender<HubInput>,
    ) -> Result<Self, BoxError> {
        Ok(Self {
            inputs,
            keychain_file,
            ready_file,
            readiness: Readiness::default(),
            processes: HashMap::new(),
            clients: HashMap::new(),
            pending: HashMap::new(),
            screens: ScreenTable::default(),
            actions: ActionsInFlight::recover(store, now_ms())?,
            needs_user: WaitingSteps::default(),
            last_apps: Vec::new(),
        })
    }

    pub async fn run(mut self, mut queue: mpsc::Receiver<HubInput>) {
        while let Some(input) = queue.recv().await {
            self.handle(input);
        }
    }

    fn handle(&mut self, input: HubInput) {
        match input {
            HubInput::ProcessConnected { name, generation, manifest, outbox } => {
                self.process_connected(name, generation, manifest, outbox)
            }
            HubInput::ProcessStopped { name, generation } => self.process_stopped(&name, generation),
            HubInput::ProcessRemoved { name } => self.process_removed(&name),
            HubInput::FromProcess { name, generation, envelope } => self.from_process(&name, generation, envelope),
            HubInput::ClientConnected { connection, outbox } => {
                self.clients.insert(connection, ClientEntry { outbox, greeted: false });
            }
            HubInput::FromClient { connection, message } => self.from_client(connection, message),
            HubInput::ClientDisconnected { connection } => self.drop_client(connection),
            HubInput::RequestExpired(key) => self.request_expired(key),
            HubInput::ProcessesStarted { names } => self.processes_started(names),
            HubInput::RegistrationDeadline => {
                self.readiness.deadline_passed();
                self.write_ready_if_ready();
            }
        }
    }

    /// Sends [`HubInput::RequestExpired`] for `key` after `seconds`.
    fn expire_after(&self, key: PendingKey, seconds: u32) {
        let inputs = self.inputs.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_secs(seconds.into())).await;
            // The hub only goes away when the runner stops; then nothing waits any more.
            let _ = inputs.send(HubInput::RequestExpired(key)).await;
        });
    }
}

fn now_ms() -> i64 {
    let since_epoch = SystemTime::now().duration_since(UNIX_EPOCH).expect("the clock is after 1970");
    i64::try_from(since_epoch.as_millis()).expect("milliseconds since 1970 fit in i64")
}

fn new_id() -> String {
    uuid::Uuid::now_v7().to_string()
}
