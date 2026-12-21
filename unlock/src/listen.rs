//! The two listening ports: binding before the NetBird address exists, the connection limit
//! shared by both, and port 7444 open only while a pairing code is valid (SPEC 2).

use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use tokio::net::{TcpListener, TcpSocket};
use tokio::sync::{Semaphore, watch};
use tokio::time::timeout;
use tokio_rustls::TlsAcceptor;

use crate::crypto::fingerprint;
use crate::http::{self, Door};
use crate::service::Service;

const BACKLOG: u32 = 64;
const RETRY_AFTER_ERROR: Duration = Duration::from_secs(1);

/// Binds with IP_FREEBIND where the platform has it, so the service can start before the
/// NetBird interface has its address (SPEC 1).
pub fn bind(address: SocketAddr) -> io::Result<TcpListener> {
    let socket = if address.is_ipv4() {
        TcpSocket::new_v4()?
    } else {
        TcpSocket::new_v6()?
    };
    socket.set_reuseaddr(true)?;
    allow_binding_an_absent_address(&socket, address.is_ipv6())?;
    socket.bind(address)?;
    socket.listen(BACKLOG)
}

#[cfg(target_os = "linux")]
fn allow_binding_an_absent_address(socket: &TcpSocket, is_ipv6: bool) -> io::Result<()> {
    use std::ffi::c_void;
    use std::os::fd::AsRawFd;

    // From <netinet/in.h> on Linux; no crate that wraps setsockopt is approved.
    const IPPROTO_IP: i32 = 0;
    const IP_FREEBIND: i32 = 15;
    const IPPROTO_IPV6: i32 = 41;
    const IPV6_FREEBIND: i32 = 78;
    unsafe extern "C" {
        fn setsockopt(fd: i32, level: i32, name: i32, value: *const c_void, length: u32) -> i32;
    }
    let (level, name) = if is_ipv6 {
        (IPPROTO_IPV6, IPV6_FREEBIND)
    } else {
        (IPPROTO_IP, IP_FREEBIND)
    };
    let enabled: i32 = 1;
    let length = u32::try_from(size_of::<i32>()).expect("4 fits in u32");
    // SAFETY: the descriptor is a live socket owned by `socket`, and the value pointer and
    // length describe `enabled`, which outlives the call.
    let result = unsafe {
        setsockopt(
            socket.as_raw_fd(),
            level,
            name,
            (&raw const enabled).cast(),
            length,
        )
    };
    if result == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

#[cfg(not(target_os = "linux"))]
fn allow_binding_an_absent_address(_socket: &TcpSocket, _is_ipv6: bool) -> io::Result<()> {
    Ok(())
}

/// Accepts until the listener fails for good. Past the connection limit a new connection is
/// closed at once; the handshake has the header timeout too.
pub async fn accept_connections(
    listener: TcpListener,
    acceptor: TlsAcceptor,
    door: Door,
    service: Arc<Service>,
    gate: Arc<Semaphore>,
) {
    loop {
        let tcp = match listener.accept().await {
            Ok((tcp, _)) => tcp,
            Err(error) => {
                eprintln!("aio-unlock: cannot accept a connection: {error}");
                tokio::time::sleep(RETRY_AFTER_ERROR).await;
                continue;
            }
        };
        let Ok(permit) = gate.clone().try_acquire_owned() else {
            continue;
        };
        let (acceptor, service) = (acceptor.clone(), service.clone());
        tokio::spawn(async move {
            let _permit = permit;
            let Ok(Ok(tls)) = timeout(service.limits.header_timeout, acceptor.accept(tcp)).await
            else {
                return;
            };
            let Some(device) = tls
                .get_ref()
                .1
                .peer_certificates()
                .and_then(|chain| chain.first())
                .map(|der| fingerprint(der))
            else {
                return;
            };
            http::serve_connection(tls, door, device, service).await;
        });
    }
}

/// Port 7444: bound while a pairing code is valid, closed when it is used, expires or dies.
/// `bound` tells where it listens, `None` while closed.
pub async fn run_pairing_door(
    address: SocketAddr,
    acceptor: TlsAcceptor,
    service: Arc<Service>,
    gate: Arc<Semaphore>,
    bound: watch::Sender<Option<SocketAddr>>,
) {
    let mut open = service.watch_pairing_open();
    loop {
        if open.wait_for(|is_open| *is_open).await.is_err() {
            return;
        }
        let listener = match bind(address) {
            Ok(listener) => listener,
            Err(error) => {
                eprintln!("aio-unlock: cannot open the pairing port {address}: {error}");
                tokio::time::sleep(RETRY_AFTER_ERROR).await;
                continue;
            }
        };
        bound.send_replace(listener.local_addr().ok());
        eprintln!("aio-unlock: pairing port open on {address}");
        tokio::select! {
            () = accept_connections(listener, acceptor.clone(), Door::Pairing, service.clone(), gate.clone()) => {}
            _ = open.wait_for(|is_open| !*is_open) => {}
        }
        bound.send_replace(None);
        eprintln!("aio-unlock: pairing port closed");
    }
}
