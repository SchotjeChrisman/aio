//! Proton Bridge's gRPC service, the one its own GUI uses (SPEC 8.7), reached through the
//! socket folder the Bridge container shares (bridge/entrypoint.sh): the Unix socket,
//! `grpcServerConfig.json` with its certificate and token, and the IMAP certificate.

pub mod codec;

use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};

use hyper_util::rt::TokioIo;
use serde::Deserialize;
use tokio::net::UnixStream;
use tonic::metadata::{AsciiMetadataValue, MetadataValue};
use tonic::service::Interceptor;
use tonic::service::interceptor::InterceptedService;
use tonic::transport::{Channel, ClientTlsConfig, Endpoint, Uri};
use tonic::{Request, Status};

use crate::error::Error;
use crate::pinned_tls::PinnedCertificate;

/// The generated messages and client of Bridge's bridge.proto (`AIO_BRIDGE_PROTO`, see build.rs).
#[allow(clippy::all, clippy::pedantic)]
pub mod proto {
    tonic::include_proto!("grpc");
}

/// The Google types bridge.proto imports, where the generated code looks for them.
#[allow(clippy::all, clippy::pedantic)]
pub mod google {
    pub mod protobuf {
        tonic::include_proto!("google.protobuf");
    }
}

pub const SERVER_CONFIG_FILE: &str = "grpcServerConfig.json";
pub const IMAP_CERTIFICATE_FILE: &str = "imap-cert.pem";
/// Bridge checks this metadata key on every call (internal/frontend/grpc/service.go).
const TOKEN_KEY: &str = "server-token";
/// Only names the TLS peer: the socket path decides where the connection goes, and the
/// pinned certificate decides whom it trusts.
const ENDPOINT: &str = "https://127.0.0.1";

pub type BridgeClient =
    proto::bridge_client::BridgeClient<InterceptedService<Channel, ServerToken>>;

/// `grpcServerConfig.json`, as Bridge writes it (internal/service/config.go).
#[derive(Deserialize, Debug)]
struct ServerConfig {
    cert: String,
    token: String,
    #[serde(rename = "fileSocketPath")]
    file_socket_path: String,
}

/// Connects to the Bridge whose socket folder is `bridge_dir`.
pub async fn connect(bridge_dir: &Path) -> Result<BridgeClient, Error> {
    let config = read_server_config(bridge_dir)?;
    let socket = socket_in(bridge_dir, &config.file_socket_path)?;
    let token = MetadataValue::try_from(config.token.as_str())
        .map_err(|_| Error::Invalid(format!("the token in {SERVER_CONFIG_FILE} is not ASCII")))?;
    let pinned = PinnedCertificate::from_pem(config.cert.as_bytes())?;
    let channel = Endpoint::from_static(ENDPOINT)
        .tls_config_with_verifier(ClientTlsConfig::new(), pinned)
        .map_err(|error| Error::Bridge(format!("TLS setup: {error}")))?
        .connect_with_connector(UnixConnector(socket))
        .await
        .map_err(|error| Error::Bridge(format!("connecting: {error}")))?;
    Ok(proto::bridge_client::BridgeClient::with_interceptor(
        channel,
        ServerToken(token),
    ))
}

/// The certificate Bridge's IMAP and SMTP serve, for STARTTLS.
pub fn imap_certificate(bridge_dir: &Path) -> Result<Arc<PinnedCertificate>, Error> {
    let pem = std::fs::read(bridge_dir.join(IMAP_CERTIFICATE_FILE))?;
    PinnedCertificate::from_pem(&pem)
}

fn read_server_config(bridge_dir: &Path) -> Result<ServerConfig, Error> {
    let text = std::fs::read_to_string(bridge_dir.join(SERVER_CONFIG_FILE))?;
    serde_json::from_str(&text)
        .map_err(|error| Error::Invalid(format!("{SERVER_CONFIG_FILE}: {error}")))
}

/// Bridge writes the socket's path as it sees it in its own container; the same folder may
/// be mounted elsewhere here, so only the file name is kept.
fn socket_in(bridge_dir: &Path, bridge_side_path: &str) -> Result<PathBuf, Error> {
    let name = Path::new(bridge_side_path)
        .file_name()
        .ok_or_else(|| Error::Invalid(format!("{SERVER_CONFIG_FILE} names no socket file")))?;
    Ok(bridge_dir.join(name))
}

/// Adds Bridge's token to every call.
#[derive(Clone)]
pub struct ServerToken(AsciiMetadataValue);

impl Interceptor for ServerToken {
    fn call(&mut self, mut request: Request<()>) -> Result<Request<()>, Status> {
        request.metadata_mut().insert(TOKEN_KEY, self.0.clone());
        Ok(request)
    }
}

/// Opens the Unix socket for every connection tonic makes; tonic adds TLS on top.
#[derive(Clone)]
struct UnixConnector(PathBuf);

impl tonic::codegen::Service<Uri> for UnixConnector {
    type Response = TokioIo<UnixStream>;
    type Error = std::io::Error;
    type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send>>;

    fn poll_ready(&mut self, _: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, _: Uri) -> Self::Future {
        let socket = self.0.clone();
        Box::pin(async move { Ok(TokioIo::new(UnixStream::connect(socket).await?)) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_socket_is_looked_for_in_the_shared_folder() {
        let socket = socket_in(
            Path::new("/run/aio/bridge"),
            "/run/bridge-socket/bridge5999",
        )
        .unwrap();
        assert_eq!(socket, Path::new("/run/aio/bridge/bridge5999"));
        assert!(socket_in(Path::new("/run/aio/bridge"), "/").is_err());
    }
}
