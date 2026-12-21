//! The two primitives taken from rustls's ring provider, since no hashing or random crate is
//! approved: SHA-256 for fingerprints and the system's secure random source.

/// Lower-case hex SHA-256 of a certificate's DER, as `devices.json` stores it (the runner
/// computes it the same way).
pub fn fingerprint(certificate_der: &[u8]) -> String {
    let sha256 = rustls::crypto::ring::cipher_suite::TLS13_AES_128_GCM_SHA256
        .tls13()
        .expect("TLS13_AES_128_GCM_SHA256 is a TLS 1.3 suite")
        .common
        .hash_provider;
    sha256
        .hash(certificate_der)
        .as_ref()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub fn random_bytes<const N: usize>() -> [u8; N] {
    let mut bytes = [0; N];
    // ring is the approved provider (DESIGN.md, build order).
    #[allow(deprecated)]
    let provider = rustls::crypto::ring::default_provider();
    provider
        .secure_random
        .fill(&mut bytes)
        .expect("the system's random source works");
    bytes
}

/// Base32 (RFC 4648 alphabet, no padding) of random bytes, one character per byte: 256 is a
/// multiple of 32, so masking keeps every character equally likely.
pub fn random_base32<const N: usize>() -> String {
    const ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    random_bytes::<N>()
        .iter()
        .map(|byte| ALPHABET[usize::from(byte & 31)] as char)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fingerprint_is_lower_case_hex_sha256() {
        assert_eq!(
            fingerprint(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn random_base32_uses_only_the_alphabet() {
        let code = random_base32::<10>();
        assert_eq!(code.len(), 10);
        assert!(
            code.chars()
                .all(|c| c.is_ascii_uppercase() || ('2'..='7').contains(&c))
        );
        assert_ne!(random_base32::<10>(), random_base32::<10>());
    }
}
