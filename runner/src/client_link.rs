//! Client connections (SPEC 4): mutual TLS on the listen address, at most 16 at a time, one
//! WebSocket each at /v1/ws carrying the JSON messages of `aio_protocol::link`.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use aio_protocol::link::{ClientMessage, RunnerMessage};
use rustls::ServerConfig;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Semaphore, mpsc, watch};
use tokio_rustls::TlsAcceptor;
use tokio_tungstenite::tungstenite::protocol::Role;

use crate::{BoxError, json_error_for_log};
use crate::devices::ActiveDevices;
use crate::hub::HubInput;
use crate::tls::fingerprint;
use crate::websocket::{self, Received, WebSocketCodec};

pub type ConnectionId = u64;

const MAX_CONNECTIONS: usize = 16;
/// SPEC 4: each connection's send queue holds at most 1000 messages.
pub const SEND_QUEUE: usize = 1000;
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(10);
const WEBSOCKET_PATH: &str = "/v1/ws";
const READ_CHUNK: usize = 64 * 1024;
/// After a failed accept (out of file descriptors, say), so the loop does not spin.
const ACCEPT_RETRY: Duration = Duration::from_millis(100);

static CONNECTION_IDS: AtomicU64 = AtomicU64::new(0);

pub async fn serve(
    listener: TcpListener,
    tls: Arc<ServerConfig>,
    devices: watch::Receiver<ActiveDevices>,
    hub: mpsc::Sender<HubInput>,
) {
    let acceptor = TlsAcceptor::from(tls);
    let slots = Arc::new(Semaphore::new(MAX_CONNECTIONS));
    loop {
        let (tcp, peer) = match listener.accept().await {
            Ok(accepted) => accepted,
            Err(error) => {
                eprintln!("aio-runner: cannot accept a connection: {error}");
                tokio::time::sleep(ACCEPT_RETRY).await;
                continue;
            }
        };
        let Ok(slot) = slots.clone().try_acquire_owned() else {
            eprintln!("aio-runner: refused a connection from {peer}: {MAX_CONNECTIONS} are open");
            continue;
        };
        let connection = CONNECTION_IDS.fetch_add(1, Ordering::Relaxed) + 1;
        let (acceptor, devices, hub) = (acceptor.clone(), devices.clone(), hub.clone());
        tokio::spawn(async move {
            if let Err(error) = serve_connection(connection, tcp, acceptor, devices, hub).await {
                eprintln!("aio-runner: connection {connection} from {peer}: {error}");
            }
            drop(slot);
        });
    }
}

async fn serve_connection(
    connection: ConnectionId,
    tcp: TcpStream,
    acceptor: TlsAcceptor,
    devices: watch::Receiver<ActiveDevices>,
    hub: mpsc::Sender<HubInput>,
) -> Result<(), BoxError> {
    let tls = tokio::time::timeout(HANDSHAKE_TIMEOUT, acceptor.accept(tcp)).await??;
    let device = tls
        .get_ref()
        .1
        .peer_certificates()
        .and_then(|certificates| certificates.first())
        .map(|certificate| fingerprint(certificate))
        .ok_or("no client certificate")?;
    let stream = tokio::time::timeout(HANDSHAKE_TIMEOUT, websocket::accept(tls, WEBSOCKET_PATH)).await??;
    let (outbox, inbox) = mpsc::channel(SEND_QUEUE);
    hub.send(HubInput::ClientConnected { connection, outbox }).await.map_err(|_| "the runner is stopping")?;
    let outcome = exchange(connection, stream, &device, devices, inbox, &hub).await;
    // The hub only goes away when the runner stops.
    let _ = hub.send(HubInput::ClientDisconnected { connection }).await;
    outcome
}

/// Passes messages both ways until either side closes, the hub drops the connection, or
/// its device stops being active.
async fn exchange<S>(
    connection: ConnectionId,
    mut stream: S,
    device: &str,
    mut devices: watch::Receiver<ActiveDevices>,
    mut inbox: mpsc::Receiver<RunnerMessage>,
    hub: &mpsc::Sender<HubInput>,
) -> Result<(), BoxError>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let mut codec = WebSocketCodec::new(Role::Server);
    let mut buffer = vec![0; READ_CHUNK];
    let mut open = true;
    while open {
        tokio::select! {
            read = stream.read(&mut buffer) => {
                let count = read?;
                open = count > 0;
                for received in codec.receive(&buffer[..count])? {
                    match received {
                        Received::Text(text) => forward(connection, &text, hub).await?,
                        Received::Closed => open = false,
                    }
                }
            }
            message = inbox.recv() => match message {
                Some(message) => codec.send(serde_json::to_string(&message)?)?,
                None => open = false,
            },
            _ = devices.changed() => {
                if !devices.borrow_and_update().contains(device) {
                    eprintln!("aio-runner: closing connection {connection}: its device is no longer active");
                    open = false;
                }
            }
        }
        stream.write_all(&codec.take_outgoing()).await?;
    }
    stream.shutdown().await?;
    Ok(())
}

async fn forward(connection: ConnectionId, text: &str, hub: &mpsc::Sender<HubInput>) -> Result<(), BoxError> {
    let message = match serde_json::from_str::<ClientMessage>(text) {
        Ok(message) => message,
        Err(error) => {
            eprintln!("aio-runner: connection {connection} sent a message that is not one: {}", json_error_for_log(&error));
            return Ok(());
        }
    };
    hub.send(HubInput::FromClient { connection, message }).await.map_err(|_| "the runner is stopping")?;
    Ok(())
}
