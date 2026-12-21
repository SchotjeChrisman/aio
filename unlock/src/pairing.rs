//! The pairing code (SPEC 3): one at a time, 10 characters of base32, valid 10 minutes for the
//! first device and 5 otherwise, dead after 5 wrong tries, readable until its new device is
//! confirmed or its time runs out. Pure: the caller passes the time.

use std::time::{Duration, SystemTime};

use crate::crypto;

pub const CODE_LENGTH: usize = 10;
pub const MAX_WRONG_TRIES: u32 = 5;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CodeKind {
    /// From the console: the new device is active at once.
    FirstDevice,
    /// From a paired device: the new device waits for that device's confirm.
    LaterDevice,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NewDevice {
    pub name: String,
    pub fingerprint: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CodeStatus {
    Open,
    Paired(NewDevice),
    /// Timed out or killed by wrong tries.
    Expired,
}

#[derive(Debug, PartialEq)]
pub enum PairRefusal {
    /// Expired, dead or already used.
    Gone,
    WrongCode,
}

#[derive(Debug, Clone)]
pub struct PairingCode {
    pub code: String,
    pub kind: CodeKind,
    pub expires_at: SystemTime,
    wrong_tries: u32,
    paired: Option<NewDevice>,
}

impl PairingCode {
    pub fn new(code: String, kind: CodeKind, expires_at: SystemTime) -> Self {
        Self {
            code,
            kind,
            expires_at,
            wrong_tries: 0,
            paired: None,
        }
    }

    pub fn random(kind: CodeKind, now: SystemTime, lifetime: Duration) -> Self {
        Self::new(crypto::random_base32::<CODE_LENGTH>(), kind, now + lifetime)
    }

    pub fn status(&self, now: SystemTime) -> CodeStatus {
        if now >= self.expires_at || self.wrong_tries >= MAX_WRONG_TRIES {
            return CodeStatus::Expired;
        }
        match &self.paired {
            Some(device) => CodeStatus::Paired(device.clone()),
            None => CodeStatus::Open,
        }
    }

    /// Port 7444 is open exactly while this holds.
    pub fn accepts_pairing(&self, now: SystemTime) -> bool {
        self.status(now) == CodeStatus::Open
    }

    /// Checks a typed code, counting a wrong one. Typing is forgiving: case and surrounding
    /// space do not matter.
    pub fn check(&mut self, typed: &str, now: SystemTime) -> Result<CodeKind, PairRefusal> {
        if !self.accepts_pairing(now) {
            return Err(PairRefusal::Gone);
        }
        if typed.trim().to_ascii_uppercase() != self.code {
            self.wrong_tries += 1;
            return Err(PairRefusal::WrongCode);
        }
        Ok(self.kind)
    }

    pub fn mark_paired(&mut self, device: NewDevice) {
        self.paired = Some(device);
    }

    /// The device this code paired that still needs a confirm.
    pub fn waiting_device(&self) -> Option<&NewDevice> {
        self.paired
            .as_ref()
            .filter(|_| self.kind == CodeKind::LaterDevice)
    }

    /// True when the code is a typed match, ignoring case, for `GET /v1/pair-code/<code>`.
    pub fn is(&self, code: &str) -> bool {
        code.trim().eq_ignore_ascii_case(&self.code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIVE_MINUTES: Duration = Duration::from_secs(300);

    fn now() -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(1_797_811_200)
    }

    fn code() -> PairingCode {
        PairingCode::new(
            "ABCDEFGHJK".into(),
            CodeKind::LaterDevice,
            now() + FIVE_MINUTES,
        )
    }

    #[test]
    fn a_random_code_is_ten_base32_characters_and_lasts_its_lifetime() {
        let code = PairingCode::random(CodeKind::FirstDevice, now(), Duration::from_secs(600));
        assert_eq!(code.code.len(), CODE_LENGTH);
        assert!(code.accepts_pairing(now() + Duration::from_secs(599)));
        assert!(!code.accepts_pairing(now() + Duration::from_secs(600)));
    }

    #[test]
    fn the_right_code_pairs_in_any_case() {
        assert_eq!(
            code().check(" abcdefghjk ", now()),
            Ok(CodeKind::LaterDevice)
        );
    }

    #[test]
    fn five_wrong_tries_kill_the_code() {
        let mut code = code();
        for _ in 0..MAX_WRONG_TRIES {
            assert_eq!(code.check("WRONGWRONG", now()), Err(PairRefusal::WrongCode));
        }
        assert_eq!(code.check("ABCDEFGHJK", now()), Err(PairRefusal::Gone));
        assert_eq!(code.status(now()), CodeStatus::Expired);
    }

    #[test]
    fn a_used_code_stays_readable_but_cannot_pair_again_and_expires_on_time() {
        let mut code = code();
        let device = NewDevice {
            name: "phone".into(),
            fingerprint: "ab".into(),
        };
        code.mark_paired(device.clone());
        assert_eq!(code.status(now()), CodeStatus::Paired(device.clone()));
        assert_eq!(code.waiting_device(), Some(&device));
        assert_eq!(code.check("ABCDEFGHJK", now()), Err(PairRefusal::Gone));
        assert_eq!(code.status(now() + FIVE_MINUTES), CodeStatus::Expired);
    }

    #[test]
    fn a_first_device_code_has_no_waiting_device() {
        let mut code = PairingCode::new(
            "ABCDEFGHJK".into(),
            CodeKind::FirstDevice,
            now() + FIVE_MINUTES,
        );
        code.mark_paired(NewDevice {
            name: "desktop".into(),
            fingerprint: "cd".into(),
        });
        assert_eq!(code.waiting_device(), None);
    }
}
