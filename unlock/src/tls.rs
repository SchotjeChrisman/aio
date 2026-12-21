//! TLS for both ports (SPEC 2, 3): TLS 1.3, a client certificate always required, no
//! tickets and no resumption. Port 7443 lets in only active devices; port 7444 any device,
//! since pairing is how a new device gets in.

use std::path::Path;
use std::sync::Arc;

use rustls::client::danger::HandshakeSignatureValid;
use rustls::crypto::{
    CryptoProvider, WebPkiSupportedAlgorithms, verify_tls12_signature, verify_tls13_signature,
};
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, UnixTime};
use rustls::server::NoServerSessionStorage;
use rustls::server::danger::{ClientCertVerified, ClientCertVerifier};
use rustls::{
    CertificateError, DigitallySignedStruct, DistinguishedName, ServerConfig, SignatureScheme,
};
use tokio::sync::watch;

use crate::BoxError;
use crate::crypto::fingerprint;
use crate::devices::ActiveDevices;

pub struct ServerIdentity {
    pub certificate: CertificateDer<'static>,
    key: PrivateKeyDer<'static>,
}

impl ServerIdentity {
    pub fn load(certificate_file: &Path, key_file: &Path) -> Result<Self, BoxError> {
        let certificate = CertificateDer::from_pem_file(certificate_file).map_err(|error| {
            format!(
                "cannot read the certificate {}: {error}",
                certificate_file.display()
            )
        })?;
        let key = PrivateKeyDer::from_pem_file(key_file).map_err(|error| {
            format!("cannot read the server key {}: {error}", key_file.display())
        })?;
        Ok(Self { certificate, key })
    }

    pub fn fingerprint(&self) -> String {
        fingerprint(&self.certificate)
    }
}

/// Port 7443: a certificate not active in devices.json fails the handshake (Rule 6).
pub fn paired_devices_config(
    identity: &ServerIdentity,
    active: watch::Receiver<ActiveDevices>,
) -> Result<Arc<ServerConfig>, BoxError> {
    config(identity, Admission::ActiveDevices(active))
}

/// Port 7444: any certificate, whose fingerprint pairing then records.
pub fn any_device_config(identity: &ServerIdentity) -> Result<Arc<ServerConfig>, BoxError> {
    config(identity, Admission::AnyDevice)
}

fn config(identity: &ServerIdentity, admission: Admission) -> Result<Arc<ServerConfig>, BoxError> {
    let provider = Arc::new(ring_provider());
    let verifier = Arc::new(DeviceVerifier {
        admission,
        algorithms: provider.signature_verification_algorithms,
    });
    let mut config = ServerConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])?
        .with_client_cert_verifier(verifier)
        .with_single_cert(vec![identity.certificate.clone()], identity.key.clone_key())?;
    // Every connection shows its certificate again, so a removed device cannot come back by
    // resuming an old session.
    config.send_tls13_tickets = 0;
    config.session_storage = Arc::new(NoServerSessionStorage {});
    Ok(Arc::new(config))
}

/// ring is the approved provider (DESIGN.md, build order); rustls deprecates it only for
/// lacking post-quantum key exchange.
#[allow(deprecated)]
fn ring_provider() -> CryptoProvider {
    rustls::crypto::ring::default_provider()
}

#[derive(Debug)]
enum Admission {
    ActiveDevices(watch::Receiver<ActiveDevices>),
    AnyDevice,
}

/// Device certificates are self-signed and pinned by fingerprint (SPEC 3), so there is no
/// chain to build and their dates do not matter; the handshake signature still proves the
/// client holds the key. The runner checks devices the same way (runner/src/tls.rs).
#[derive(Debug)]
struct DeviceVerifier {
    admission: Admission,
    algorithms: WebPkiSupportedAlgorithms,
}

impl ClientCertVerifier for DeviceVerifier {
    fn root_hint_subjects(&self) -> &[DistinguishedName] {
        &[]
    }

    fn verify_client_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _now: UnixTime,
    ) -> Result<ClientCertVerified, rustls::Error> {
        let admitted = match &self.admission {
            Admission::ActiveDevices(active) => active.borrow().contains(&fingerprint(end_entity)),
            Admission::AnyDevice => true,
        };
        if admitted {
            Ok(ClientCertVerified::assertion())
        } else {
            Err(rustls::Error::InvalidCertificate(
                CertificateError::ApplicationVerificationFailure,
            ))
        }
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        certificate: &CertificateDer<'_>,
        signature: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls12_signature(message, certificate, signature, &self.algorithms)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        certificate: &CertificateDer<'_>,
        signature: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls13_signature(message, certificate, signature, &self.algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.algorithms.supported_schemes()
    }
}
