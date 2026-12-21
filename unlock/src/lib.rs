//! The unlock service (SPEC 2, 3): opens the encrypted volume when a paired device sends the
//! passphrase, starts AIO, and pairs and removes devices. Runs on the host as root.

mod api;
mod attempts;
pub mod certificate;
pub mod console;
mod console_code;
pub mod crypto;
pub mod devices;
mod files;
pub mod host;
mod http;
pub mod install;
mod listen;
pub mod pairing;
mod service;
pub mod settings;
mod tls;
mod unlock;
pub mod utc;
pub mod volume;

use std::error::Error;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::SystemTime;

use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::{Semaphore, watch};
use tokio::task::JoinHandle;
use tokio_rustls::TlsAcceptor;

pub use crate::api::LockState;
use crate::host::{Host, SystemHost};
use crate::http::Door;
pub use crate::service::Service;
use crate::settings::{Limits, ServeSettings};
use crate::tls::ServerIdentity;

pub type BoxError = Box<dyn Error + Send + Sync>;

/// A started service. Dropping it stops it.
pub struct Running {
    pub address: SocketAddr,
    /// Where port 7444 listens, `None` while it is closed.
    pub pairing_address: watch::Receiver<Option<SocketAddr>>,
    pub service: Arc<Service>,
    tasks: Vec<JoinHandle<()>>,
}

impl Drop for Running {
    fn drop(&mut self) {
        self.tasks.iter().for_each(JoinHandle::abort);
    }
}

pub async fn start(
    settings: ServeSettings,
    limits: Limits,
    host: Arc<dyn Host>,
) -> Result<Running, BoxError> {
    let paths = &settings.paths;
    let identity =
        ServerIdentity::load(&paths.server_certificate_file(), &paths.server_key_file())?;
    let service = Arc::new(Service::new(
        paths.clone(),
        limits.clone(),
        settings.units.clone(),
        host,
        identity.fingerprint(),
    )?);
    let paired_devices = TlsAcceptor::from(tls::paired_devices_config(
        &identity,
        service.watch_active_devices(),
    )?);
    let any_device = TlsAcceptor::from(tls::any_device_config(&identity)?);
    let listener = listen::bind(SocketAddr::new(settings.listen, settings.port))?;
    let address = listener.local_addr()?;
    let gate = Arc::new(Semaphore::new(limits.max_connections));
    let (bound, pairing_address) = watch::channel(None);

    let resuming = service.clone();
    let ticking = service.clone();
    let tasks = vec![
        tokio::spawn(listen::accept_connections(
            listener,
            paired_devices,
            Door::PairedDevices,
            service.clone(),
            gate.clone(),
        )),
        tokio::spawn(listen::run_pairing_door(
            SocketAddr::new(settings.listen, settings.pair_port),
            any_device,
            service.clone(),
            gate,
            bound,
        )),
        tokio::spawn(async move {
            if let Err(error) = tokio::task::spawn_blocking(move || resuming.resume()).await {
                eprintln!("aio-unlock: looking at the volume failed: {error}");
            }
        }),
        tokio::spawn(async move {
            loop {
                ticking.tick(SystemTime::now());
                tokio::time::sleep(ticking.limits.tick).await;
            }
        }),
    ];
    eprintln!(
        "aio-unlock: listening on {address}, server fingerprint {}",
        identity.fingerprint()
    );
    Ok(Running {
        address,
        pairing_address,
        service,
        tasks,
    })
}

/// `aio-unlock serve`: runs with the real host until SIGTERM or SIGINT.
pub async fn serve(settings: ServeSettings) -> Result<(), BoxError> {
    let _running = start(settings, Limits::default(), Arc::new(SystemHost)).await?;
    let mut terminate = signal(SignalKind::terminate())?;
    let mut interrupt = signal(SignalKind::interrupt())?;
    tokio::select! {
        _ = terminate.recv() => {}
        _ = interrupt.recv() => {}
    }
    Ok(())
}
