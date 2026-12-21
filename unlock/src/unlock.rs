//! Unlocking (SPEC 2): open the volume with the passphrase, mount it, hand the runner its
//! key and the failed attempts, start the units and wait for the runner; and on start, pick
//! up a volume a restart left open. Runs on a blocking thread: every step is a command.

use std::io;
use std::path::Path;
use std::time::{Instant, SystemTime};

use crate::api::{ApiError, FailedAttempt, LockState, UnlockAnswer};
use crate::service::Service;
use crate::volume::{self, KeyError};
use crate::{files, utc};

/// The AIO container's root on the host (SPEC 1).
pub const AIO_HOST_ID: u32 = 200_000;
const READY_POLL: std::time::Duration = std::time::Duration::from_millis(100);
const RUNNER_NOT_READY: &str = "runner not ready";

impl Service {
    pub fn unlock(
        &self,
        device_fingerprint: &str,
        passphrase: &[u8],
    ) -> Result<UnlockAnswer, ApiError> {
        self.begin_unlock(SystemTime::now())?;
        let result = self.unlock_volume(device_fingerprint, passphrase);
        // After a failed undo the volume may still be open; the state says what is true.
        let lock = if result.is_ok() || volume::is_open(&*self.host) {
            LockState::Unlocked
        } else {
            LockState::Locked
        };
        self.state().lock = lock;
        result
    }

    /// One unlock at a time, and none during the wait after a wrong passphrase.
    fn begin_unlock(&self, now: SystemTime) -> Result<(), ApiError> {
        let mut state = self.state();
        match state.lock {
            LockState::Unlocking => return Err(ApiError::conflict("an unlock is already running")),
            LockState::Unlocked => return Err(ApiError::conflict("already unlocked")),
            LockState::Locked => {}
        }
        if let Some(wait) = state.attempts.retry_after(now) {
            return Err(ApiError::new(429, "wait before the next try").retry_after(wait));
        }
        state.lock = LockState::Unlocking;
        Ok(())
    }

    fn unlock_volume(
        &self,
        device_fingerprint: &str,
        passphrase: &[u8],
    ) -> Result<UnlockAnswer, ApiError> {
        match volume::open(&*self.host, &self.paths.image, passphrase) {
            Ok(()) => {}
            Err(KeyError::WrongKey) => {
                return Err(self.wrong_passphrase(device_fingerprint, SystemTime::now()));
            }
            Err(KeyError::Failed(error)) => {
                eprintln!("aio-unlock: unlock failed: {error}");
                return Err(ApiError::internal(error));
            }
        }
        eprintln!("aio-unlock: volume opened");
        self.reset_attempts();
        if let Err(error) = self.mount_and_start() {
            eprintln!("aio-unlock: unlock failed after opening the volume: {error}");
            self.undo_unlock();
            return Err(ApiError::internal(error));
        }
        Ok(self.wait_for_runner())
    }

    fn wrong_passphrase(&self, device_fingerprint: &str, now: SystemTime) -> ApiError {
        eprintln!("aio-unlock: wrong passphrase");
        let mut state = self.state();
        state.attempts.record_failure(now);
        let wait = state.attempts.retry_after(now).unwrap_or_default();
        let saved = files::write_json(&self.paths.attempts_file(), &state.attempts, files::PRIVATE);
        drop(state);
        let recorded = self.record_failed_attempt(self.device_name(device_fingerprint), now);
        if let Some(error) = saved
            .err()
            .map(|error| error.to_string())
            .or(recorded.err())
        {
            // The wait still holds in memory; only a restart would lose it.
            eprintln!("aio-unlock: cannot record the wrong passphrase: {error}");
        }
        ApiError::new(403, "wrong passphrase").retry_after(wait)
    }

    fn reset_attempts(&self) {
        let mut state = self.state();
        state.attempts = Default::default();
        if let Err(error) =
            files::write_json(&self.paths.attempts_file(), &state.attempts, files::PRIVATE)
        {
            eprintln!(
                "aio-unlock: cannot reset {}: {error}",
                self.paths.attempts_file().display()
            );
        }
    }

    fn mount_and_start(&self) -> Result<(), String> {
        volume::mount(&*self.host, &self.paths.data)?;
        self.copy_server_key()?;
        self.move_failed_attempts()?;
        remove_if_there(&self.paths.ready_file())
            .map_err(|error| format!("cannot remove the stale run/ready: {error}"))?;
        self.start_units()
    }

    fn start_units(&self) -> Result<(), String> {
        self.units
            .iter()
            .try_for_each(|unit| volume::start_unit(&*self.host, unit))
    }

    /// The runner's TLS key lives on the volume, readable only by the AIO container's root.
    fn copy_server_key(&self) -> Result<(), String> {
        let key = std::fs::read(self.paths.server_key_file()).map_err(|error| {
            format!(
                "cannot read {}: {error}",
                self.paths.server_key_file().display()
            )
        })?;
        self.ensure_aio_folder(&self.paths.runner_dir())?;
        let copy = self.paths.runner_server_key_file();
        files::write_atomically(&copy, &key, files::PRIVATE)
            .map_err(|error| format!("cannot write {}: {error}", copy.display()))?;
        volume::chown(&*self.host, &copy, AIO_HOST_ID, AIO_HOST_ID)
    }

    /// The failed attempts move onto the volume for the runner to show, once per device, and
    /// the list outside the volume starts empty again.
    fn move_failed_attempts(&self) -> Result<(), String> {
        let failed: Vec<FailedAttempt> = files::read_json(&self.paths.failed_file())?;
        if failed.is_empty() {
            return Ok(());
        }
        self.ensure_aio_folder(&self.paths.run_dir())?;
        let moved_file = self.paths.moved_failed_file();
        // Entries the runner has not shown everywhere yet stay, with whatever it added to them.
        let mut moved: Vec<serde_json::Value> = files::read_json(&moved_file)?;
        moved.extend(
            failed
                .iter()
                .map(|attempt| serde_json::to_value(attempt).expect("plain strings serialize")),
        );
        let write_error =
            |error: io::Error| format!("cannot write {}: {error}", moved_file.display());
        files::write_json(&moved_file, &moved, files::PRIVATE).map_err(write_error)?;
        volume::chown(&*self.host, &moved_file, AIO_HOST_ID, AIO_HOST_ID)?;
        files::write_json(
            &self.paths.failed_file(),
            &Vec::<FailedAttempt>::new(),
            files::PUBLIC,
        )
        .map_err(|error| {
            format!(
                "cannot empty {}: {error}",
                self.paths.failed_file().display()
            )
        })
    }

    fn ensure_aio_folder(&self, folder: &Path) -> Result<(), String> {
        if folder.is_dir() {
            return Ok(());
        }
        std::fs::create_dir_all(folder)
            .map_err(|error| format!("cannot make {}: {error}", folder.display()))?;
        volume::chown(&*self.host, folder, AIO_HOST_ID, AIO_HOST_ID)
    }

    /// Back to locked after a failure past the open: nothing may stay readable (Rule 1).
    fn undo_unlock(&self) {
        let host = &*self.host;
        let mut results: Vec<Result<(), String>> = self
            .units
            .iter()
            .rev()
            .map(|unit| volume::stop_unit(host, unit))
            .collect();
        if volume::is_mounted(host, &self.paths.data) {
            results.push(volume::unmount(host, &self.paths.data));
        }
        results.push(volume::close(host));
        for error in results.into_iter().filter_map(Result::err) {
            eprintln!("aio-unlock: while undoing the unlock: {error}");
        }
    }

    fn wait_for_runner(&self) -> UnlockAnswer {
        let deadline = Instant::now() + self.limits.ready_wait;
        while !self.paths.ready_file().exists() {
            if Instant::now() >= deadline {
                eprintln!("aio-unlock: unlocked, but the runner was not ready in time");
                return UnlockAnswer {
                    state: LockState::Unlocked,
                    warning: Some(RUNNER_NOT_READY.into()),
                };
            }
            std::thread::sleep(READY_POLL);
        }
        eprintln!("aio-unlock: unlocked, runner ready");
        UnlockAnswer {
            state: LockState::Unlocked,
            warning: None,
        }
    }

    /// On start: a volume still open and mounted (a restart of this service, or a crash
    /// mid-unlock) gets its units started again, so AIO is never open but not running. A
    /// volume open but not mounted is closed.
    pub fn resume(&self) {
        let host = &*self.host;
        let lock = match (
            volume::is_open(host),
            volume::is_mounted(host, &self.paths.data),
        ) {
            (true, true) => {
                eprintln!("aio-unlock: the volume is already open; starting the units again");
                if let Err(error) = self.start_units() {
                    eprintln!("aio-unlock: cannot start the units: {error}");
                }
                self.wait_for_runner();
                LockState::Unlocked
            }
            (true, false) => {
                eprintln!("aio-unlock: closing the volume left open but not mounted");
                if let Err(error) = volume::close(host) {
                    eprintln!("aio-unlock: {error}");
                }
                LockState::Locked
            }
            _ => LockState::Locked,
        };
        eprintln!(
            "aio-unlock: {} at {}",
            if lock == LockState::Locked {
                "locked"
            } else {
                "unlocked"
            },
            utc::rfc3339(SystemTime::now())
        );
        self.state().lock = lock;
    }
}

fn remove_if_there(path: &Path) -> io::Result<()> {
    match std::fs::remove_file(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}
