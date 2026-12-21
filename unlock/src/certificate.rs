//! The server's self-signed certificate (SPEC 1), made at setup: ECDSA P-256, since Dart's
//! TLS client cannot check an Ed25519 server signature, valid 20 years.

use std::time::SystemTime;

use rcgen::{CertificateParams, DnType, KeyPair, PKCS_ECDSA_P256_SHA256, date_time_ymd};

use crate::utc;

const VALID_YEARS: i64 = 20;
/// Clients pin the certificate by fingerprint, so the name only labels it.
const SERVER_NAME: &str = "aio";

pub struct ServerCertificate {
    pub certificate_pem: String,
    pub key_pem: String,
}

pub fn make(now: SystemTime) -> Result<ServerCertificate, rcgen::Error> {
    let key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256)?;
    let mut params = CertificateParams::new(vec![SERVER_NAME.to_string()])?;
    params
        .distinguished_name
        .push(DnType::CommonName, SERVER_NAME);
    let today = utc::date_of(now);
    let (year, month, day) = ymd(today.year, today.month, today.day);
    params.not_before = date_time_ymd(year, month, day);
    // 29 February has no twin in most years twenty on.
    let (year, month, day) = ymd(today.year + VALID_YEARS, today.month, today.day.min(28));
    params.not_after = date_time_ymd(year, month, day);
    let certificate = params.self_signed(&key)?;
    Ok(ServerCertificate {
        certificate_pem: certificate.pem(),
        key_pem: key.serialize_pem(),
    })
}

/// rcgen's date type comes from the `time` crate, which is not a direct dependency.
fn ymd(year: i64, month: u32, day: u32) -> (i32, u8, u8) {
    (
        i32::try_from(year).expect("years of this era fit in i32"),
        u8::try_from(month).expect("a month is 1..=12"),
        u8::try_from(day).expect("a day is 1..=31"),
    )
}

#[cfg(test)]
mod tests {
    use rustls::pki_types::CertificateDer;
    use rustls::pki_types::pem::PemObject;

    use super::*;

    #[test]
    fn makes_a_p256_certificate_and_key_that_rustls_reads() {
        let made = make(SystemTime::now()).unwrap();
        let der = CertificateDer::from_pem_slice(made.certificate_pem.as_bytes()).unwrap();
        assert!(!der.is_empty());
        assert!(made.key_pem.contains("PRIVATE KEY"));
        // The OID of prime256v1 appears in the certificate's public key info.
        let prime256v1 = [0x06, 0x08, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x03, 0x01, 0x07];
        assert!(
            der.windows(prime256v1.len())
                .any(|window| window == prime256v1)
        );
    }
}
