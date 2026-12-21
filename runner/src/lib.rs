//! The runner: starts the processes, routes their envelopes and serves the clients over
//! mutual TLS (SPEC 4, 5).

mod access;
mod action_outcome;
mod action_store;
mod atomic_file;
mod client_link;
mod devices;
mod hub;
mod keychain;
mod manifest_check;
mod process_runner;
mod readiness;
mod screens;
pub mod settings;
mod supervisor;
pub mod tls;
mod uids;
pub mod websocket;

use std::error::Error;
use std::sync::Arc;

use tokio::net::TcpListener;
use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::mpsc;

use crate::action_store::ActionStore;
use crate::hub::Hub;
use crate::settings::Settings;

pub type BoxError = Box<dyn Error + Send + Sync>;

/// How many inputs may wait for the hub before their senders wait.
const HUB_QUEUE: usize = 4096;

/// A JSON error for the log. serde's own message can quote the offending value, which may
/// be content, so only its kind and position are kept.
fn json_error_for_log(error: &serde_json::Error) -> String {
    format!("{:?} error at line {} column {}", error.classify(), error.line(), error.column())
}

/// A `run/ready` left by an earlier run would tell the unlock service this run is ready.
fn remove_stale_ready_file(ready_file: &std::path::Path) -> std::io::Result<()> {
    if let Some(folder) = ready_file.parent() {
        std::fs::create_dir_all(folder)?;
    }
    match std::fs::remove_file(ready_file) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// Runs until SIGTERM or SIGINT. Returning drops every child, which kills it.
pub async fn run(settings: Settings) -> Result<(), BoxError> {
    let settings = Arc::new(settings);
    std::fs::create_dir_all(&settings.run)?;
    remove_stale_ready_file(&settings.ready_file())?;
    let actions = ActionStore::open(&settings.actions_file())?;
    let devices = devices::watch(settings.devices.clone());
    let tls = tls::server_config(&settings.certificate, &settings.server_key_file(), devices.clone())?;
    let listener = TcpListener::bind(settings.listen).await?;
    let mut terminate = signal(SignalKind::terminate())?;
    let mut interrupt = signal(SignalKind::interrupt())?;

    let (hub_inputs, hub_queue) = mpsc::channel(HUB_QUEUE);
    let hub = Hub::new(actions, settings.keychain_file(), settings.ready_file(), hub_inputs.clone())?;
    tokio::spawn(supervisor::supervise(settings.clone(), hub_inputs.clone()));
    tokio::spawn(client_link::serve(listener, tls, devices, hub_inputs));
    eprintln!("aio-runner: listening on {}", settings.listen);

    tokio::select! {
        () = hub.run(hub_queue) => {}
        _ = terminate.recv() => {}
        _ = interrupt.recv() => {}
    }
    Ok(())
}
