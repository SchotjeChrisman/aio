//! The service's shared state and the operations the API offers on it, except unlocking
//! (unlock.rs): the device list, the pairing code and the failed attempts.

use std::sync::{Arc, Mutex, MutexGuard};
use std::time::SystemTime;

use tokio::sync::watch;

use crate::api::{
    ApiError, ConfirmAnswer, FailedAttempt, LockState, NewDeviceAnswer, PairAnswer, PairCodeAnswer,
    PairCodeState, PairCodeStatusAnswer, PairRequest, StateAnswer,
};
use crate::attempts::Attempts;
use crate::devices::{ActiveDevices, Device, DeviceList, DeviceState};
use crate::host::Host;
use crate::pairing::{CodeKind, CodeStatus, NewDevice, PairRefusal, PairingCode};
use crate::settings::{Limits, Paths};
use crate::{console_code, files, utc, volume};

/// Below this much free space on the host disk the state carries a warning (SPEC 2).
const LOW_FREE_SPACE_BYTES: u64 = 10_000_000_000;
const MAX_DEVICE_NAME_CHARS: usize = 64;

pub struct Service {
    pub(crate) paths: Paths,
    pub(crate) limits: Limits,
    pub(crate) units: Vec<String>,
    pub(crate) host: Arc<dyn Host>,
    server_fingerprint: String,
    state: Mutex<State>,
    pairing_open: watch::Sender<bool>,
    /// The code and its status, so a change wakes the long polls.
    pairing_changed: watch::Sender<Option<(String, CodeStatus)>>,
}

pub(crate) struct State {
    pub(crate) lock: LockState,
    pub(crate) attempts: Attempts,
    devices: DeviceList,
    code: Option<PairingCode>,
}

impl Service {
    /// Starts `unlocking` until `resume` has looked at the volume, so no unlock can race it.
    pub fn new(
        paths: Paths,
        limits: Limits,
        units: Vec<String>,
        host: Arc<dyn Host>,
        server_fingerprint: String,
    ) -> Result<Self, String> {
        let mut devices = DeviceList::load(paths.devices_file())?;
        // Codes live only in memory, so a device left waiting before a restart can never
        // be confirmed through its code.
        devices
            .remove_all_waiting()
            .map_err(|error| format!("cannot drop the waiting devices: {error}"))?;
        let attempts = files::read_json(&paths.attempts_file())?;
        let state = State {
            lock: LockState::Unlocking,
            attempts,
            devices,
            code: None,
        };
        Ok(Self {
            paths,
            limits,
            units,
            host,
            server_fingerprint,
            state: Mutex::new(state),
            pairing_open: watch::channel(false).0,
            pairing_changed: watch::channel(None).0,
        })
    }

    pub(crate) fn state(&self) -> MutexGuard<'_, State> {
        self.state
            .lock()
            .expect("no thread panics while holding the service state")
    }

    pub fn lock_state(&self) -> LockState {
        self.state().lock
    }

    pub fn watch_active_devices(&self) -> watch::Receiver<ActiveDevices> {
        self.state().devices.watch_active()
    }

    pub fn watch_pairing_open(&self) -> watch::Receiver<bool> {
        self.pairing_open.subscribe()
    }

    pub fn watch_pairing_changes(&self) -> watch::Receiver<Option<(String, CodeStatus)>> {
        self.pairing_changed.subscribe()
    }

    /// Blocks on `df`: call it off the async threads.
    pub fn state_answer(&self) -> Result<StateAnswer, ApiError> {
        let failed_attempts =
            files::read_json(&self.paths.failed_file()).map_err(ApiError::internal)?;
        Ok(StateAnswer {
            state: self.lock_state(),
            failed_attempts,
            warning: self.free_space_warning(),
        })
    }

    fn free_space_warning(&self) -> Option<String> {
        let image_folder = self.paths.image.parent()?;
        match volume::free_bytes(&*self.host, image_folder) {
            Ok(free) if free < LOW_FREE_SPACE_BYTES => Some(format!(
                "the server's disk has {:.1} GB free; writes inside AIO fail when it is full",
                free as f64 / 1e9
            )),
            Ok(_) => None,
            Err(error) => {
                eprintln!("aio-unlock: cannot read the free space: {error}");
                None
            }
        }
    }

    pub fn devices(&self) -> Vec<Device> {
        self.state().devices.all().to_vec()
    }

    pub fn device_name(&self, fingerprint: &str) -> String {
        let state = self.state();
        state
            .devices
            .find(fingerprint)
            .map_or_else(|| fingerprint.to_string(), |device| device.name.clone())
    }

    pub(crate) fn record_failed_attempt(
        &self,
        device: String,
        at: SystemTime,
    ) -> Result<(), String> {
        let path = self.paths.failed_file();
        let mut failed: Vec<FailedAttempt> = files::read_json(&path)?;
        failed.push(FailedAttempt {
            device,
            at: utc::rfc3339(at),
        });
        files::write_json(&path, &failed, files::PUBLIC)
            .map_err(|error| format!("cannot write {}: {error}", path.display()))
    }

    /// A code a paired device asked for, for a later device.
    pub fn new_later_device_code(&self, now: SystemTime) -> Result<PairCodeAnswer, ApiError> {
        self.take_console_code(now);
        let code = PairingCode::random(
            CodeKind::LaterDevice,
            now,
            self.limits.later_device_code_lifetime,
        );
        let answer = PairCodeAnswer {
            code: code.code.clone(),
            expires_at: utc::rfc3339(code.expires_at),
            server_fingerprint: self.server_fingerprint.clone(),
        };
        self.install_code(code, now)?;
        Ok(answer)
    }

    /// One code at a time: a new one replaces the old, and a device the old one left waiting
    /// can no longer be confirmed, so it is dropped (spec choice).
    pub fn install_code(&self, code: PairingCode, now: SystemTime) -> Result<(), ApiError> {
        let mut state = self.state();
        if let Some(waiting) = state
            .code
            .as_ref()
            .and_then(PairingCode::waiting_device)
            .cloned()
        {
            state.devices.remove_waiting(&waiting.fingerprint)?;
        }
        state.code = Some(code);
        self.publish_pairing(&state, now);
        Ok(())
    }

    /// `None` for a code this service does not hold (never issued, replaced or confirmed).
    pub fn code_status(&self, code: &str, now: SystemTime) -> Option<PairCodeStatusAnswer> {
        let state = self.state();
        let current = state.code.as_ref().filter(|current| current.is(code))?;
        Some(match current.status(now) {
            CodeStatus::Open => PairCodeStatusAnswer {
                state: PairCodeState::Open,
                device: None,
            },
            CodeStatus::Expired => PairCodeStatusAnswer {
                state: PairCodeState::Expired,
                device: None,
            },
            CodeStatus::Paired(device) => PairCodeStatusAnswer {
                state: PairCodeState::Paired,
                device: Some(NewDeviceAnswer {
                    name: device.name,
                    fingerprint: device.fingerprint,
                }),
            },
        })
    }

    /// `POST /v1/pair` on port 7444, from a device with certificate `fingerprint`.
    pub fn pair(
        &self,
        fingerprint: &str,
        request: PairRequest,
        now: SystemTime,
    ) -> Result<PairAnswer, ApiError> {
        self.take_console_code(now);
        let name = valid_device_name(&request.name)?;
        let mut state = self.state();
        let State { code, devices, .. } = &mut *state;
        let Some(code) = code.as_mut() else {
            return Err(ApiError::new(410, "no pairing code is valid"));
        };
        let checked = code.check(&request.code, now);
        let kind = match checked {
            Ok(kind) => kind,
            Err(refusal) => {
                self.publish_pairing(&state, now);
                return Err(match refusal {
                    PairRefusal::Gone => ApiError::new(410, "this pairing code is no longer valid"),
                    PairRefusal::WrongCode => ApiError::new(403, "wrong pairing code"),
                });
            }
        };
        if devices.find(fingerprint).is_some() {
            return Err(ApiError::conflict(
                "this device is already in the device list",
            ));
        }
        let device_state = match kind {
            CodeKind::FirstDevice => DeviceState::Active,
            CodeKind::LaterDevice => DeviceState::Waiting,
        };
        devices.add(Device {
            name: name.clone(),
            fingerprint: fingerprint.to_string(),
            state: device_state,
            added: utc::rfc3339(now),
        })?;
        code.mark_paired(NewDevice {
            name,
            fingerprint: fingerprint.to_string(),
        });
        self.publish_pairing(&state, now);
        Ok(PairAnswer {
            state: device_state,
            fingerprint: fingerprint.to_string(),
        })
    }

    /// A paired device's yes to a waiting one. Its code is done and no longer readable.
    pub fn confirm(&self, fingerprint: &str, now: SystemTime) -> Result<ConfirmAnswer, ApiError> {
        self.take_console_code(now);
        let mut state = self.state();
        // A code may have run out since the last tick; its device must not be confirmed.
        drop_device_of_expired_code(&mut state, now);
        if !state.devices.confirm(fingerprint)? {
            return Err(ApiError::not_found("no such device"));
        }
        if state
            .code
            .as_ref()
            .and_then(PairingCode::waiting_device)
            .is_some_and(|device| device.fingerprint == fingerprint)
        {
            state.code = None;
            self.publish_pairing(&state, now);
        }
        Ok(ConfirmAnswer {
            state: DeviceState::Active,
        })
    }

    pub fn remove(&self, fingerprint: &str) -> Result<(), ApiError> {
        if self.state().devices.remove(fingerprint)? {
            Ok(())
        } else {
            Err(ApiError::not_found("no such device"))
        }
    }

    /// Runs every `limits.tick`: takes over a code made on the console, and once the code's
    /// time is up drops the device it left waiting and closes port 7444.
    pub fn tick(&self, now: SystemTime) {
        self.take_console_code(now);
        let mut state = self.state();
        drop_device_of_expired_code(&mut state, now);
        self.publish_pairing(&state, now);
    }

    /// Also run before every pairing request, so a console code made just before it is in
    /// force (replacing the old code and its waiting device) without waiting for the tick.
    fn take_console_code(&self, now: SystemTime) {
        match console_code::take(&self.paths.first_device_code_file(), now) {
            Ok(Some(code)) => {
                if let Err(error) = self.install_code(code, now) {
                    eprintln!(
                        "aio-unlock: cannot take over the console's pairing code: {}",
                        error.message
                    );
                }
            }
            Ok(None) => {}
            Err(error) => eprintln!("aio-unlock: {error}"),
        }
    }

    fn publish_pairing(&self, state: &State, now: SystemTime) {
        let open = state
            .code
            .as_ref()
            .is_some_and(|code| code.accepts_pairing(now));
        self.pairing_open
            .send_if_modified(|current| std::mem::replace(current, open) != open);
        let status = state
            .code
            .as_ref()
            .map(|code| (code.code.clone(), code.status(now)));
        self.pairing_changed
            .send_if_modified(|current| std::mem::replace(current, status.clone()) != status);
    }
}

/// Once a code's time is up, the device it left waiting is dropped (SPEC 3).
fn drop_device_of_expired_code(state: &mut State, now: SystemTime) {
    let Some(waiting) = state
        .code
        .as_ref()
        .filter(|code| code.status(now) == CodeStatus::Expired)
        .and_then(PairingCode::waiting_device)
        .cloned()
    else {
        return;
    };
    if let Err(error) = state.devices.remove_waiting(&waiting.fingerprint) {
        eprintln!("aio-unlock: cannot drop the unconfirmed device: {error}");
    }
}

fn valid_device_name(name: &str) -> Result<String, ApiError> {
    let name = name.trim();
    let length = name.chars().count();
    if length == 0 || length > MAX_DEVICE_NAME_CHARS || name.chars().any(char::is_control) {
        return Err(ApiError::bad_request(format!(
            "a device name is 1 to {MAX_DEVICE_NAME_CHARS} characters, no control characters"
        )));
    }
    Ok(name.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_names_are_checked_at_the_door() {
        assert_eq!(valid_device_name("  Phone ").unwrap(), "Phone");
        assert_eq!(valid_device_name("").unwrap_err().status, 400);
        assert_eq!(valid_device_name(&"x".repeat(65)).unwrap_err().status, 400);
        assert_eq!(valid_device_name("a\nb").unwrap_err().status, 400);
    }
}
