//! Mutual TLS for the client link (SPEC 4): TLS 1.3 only, a client certificate required and
//! accepted only if its fingerprint is an active paired device, and no resumption.

use std::path::Path;
use std::sync::Arc;

use rustls::client::danger::HandshakeSignatureValid;
use rustls::crypto::{WebPkiSupportedAlgorithms, verify_tls12_signature, verify_tls13_signature};
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, UnixTime};
use rustls::server::danger::{ClientCertVerified, ClientCertVerifier};
use rustls::server::NoServerSessionStorage;
use rustls::{CertificateError, DigitallySignedStruct, DistinguishedName, ServerConfig, SignatureScheme};
use tokio::sync::watch;

use crate::BoxError;
use crate::devices::ActiveDevices;

/// Lower-case hex SHA-256 of a certificate's DER, as `devices.json` stores it.
pub fn fingerprint(certificate_der: &[u8]) -> String {
    // rustls's own SHA-256, reached through a cipher suite, since no hashing crate is approved.
    let sha256 = rustls::crypto::ring::cipher_suite::TLS13_AES_128_GCM_SHA256
        .tls13()
        .expect("TLS13_AES_128_GCM_SHA256 is a TLS 1.3 suite")
        .common
        .hash_provider;
    sha256.hash(certificate_der).as_ref().iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn server_config(
    certificate_file: &Path,
    key_file: &Path,
    devices: watch::Receiver<ActiveDevices>,
) -> Result<Arc<ServerConfig>, BoxError> {
    let certificate = CertificateDer::from_pem_file(certificate_file)
        .map_err(|error| format!("cannot read the certificate {}: {error}", certificate_file.display()))?;
    let key = PrivateKeyDer::from_pem_file(key_file)
        .map_err(|error| format!("cannot read the server key {}: {error}", key_file.display()))?;
    // ring is the approved provider (DESIGN.md, build order); rustls deprecates it only for
    // lacking post-quantum key exchange.
    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let verifier = Arc::new(PairedDeviceVerifier { devices, algorithms: provider.signature_verification_algorithms });
    let mut config = ServerConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])?
        .with_client_cert_verifier(verifier)
        .with_single_cert(vec![certificate], key)?;
    // No tickets and no session cache: every connection shows its certificate again, so a
    // removed device cannot come back by resuming an old session (Rule 6).
    config.send_tls13_tickets = 0;
    config.session_storage = Arc::new(NoServerSessionStorage {});
    Ok(Arc::new(config))
}

#[derive(Debug)]
struct PairedDeviceVerifier {
    devices: watch::Receiver<ActiveDevices>,
    algorithms: WebPkiSupportedAlgorithms,
}

impl ClientCertVerifier for PairedDeviceVerifier {
    fn root_hint_subjects(&self) -> &[DistinguishedName] {
        &[]
    }

    /// Device certificates are self-signed and pinned by fingerprint, so there is no chain
    /// to build and their dates do not matter; the handshake signature still proves the
    /// client holds the key.
    fn verify_client_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _now: UnixTime,
    ) -> Result<ClientCertVerified, rustls::Error> {
        if self.devices.borrow().contains(&fingerprint(end_entity)) {
            Ok(ClientCertVerified::assertion())
        } else {
            Err(rustls::Error::InvalidCertificate(CertificateError::ApplicationVerificationFailure))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fingerprint_is_lower_case_hex_sha256() {
        assert_eq!(fingerprint(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }
}
