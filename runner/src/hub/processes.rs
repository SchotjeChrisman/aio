//! Processes coming and going, delivering envelopes to them, the apps list clients see, and
//! `run/ready` once the processes started at launch have registered or failed.

use aio_protocol::envelope::Envelope;
use aio_protocol::link::{AppEntry, AppsMessage, RunnerMessage};
use aio_protocol::process::Manifest;
use serde_json::json;
use tokio::sync::mpsc;
use tokio::sync::mpsc::error::TrySendError;

use super::needs_user::NEEDS_USER_BADGE;
use super::{Hub, HubInput, ProcessEntry, ProcessLink};
use crate::atomic_file::write_atomically;
use crate::readiness::REGISTRATION_DEADLINE;

impl Hub {
    pub(super) fn process_connected(
        &mut self,
        name: String,
        generation: u64,
        manifest: Manifest,
        outbox: mpsc::Sender<Envelope>,
    ) {
        let link = Some(ProcessLink { generation, outbox, registered: false });
        match self.processes.get_mut(&name) {
            Some(entry) => {
                entry.manifest = manifest;
                entry.link = link;
            }
            None => {
                self.processes.insert(name, ProcessEntry { manifest, link, registration: None });
            }
        }
    }

    pub(super) fn process_stopped(&mut self, name: &str, generation: u64) {
        self.readiness.stopped(name);
        self.write_ready_if_ready();
        let is_current = self
            .processes
            .get(name)
            .and_then(|entry| entry.link.as_ref())
            .is_some_and(|link| link.generation == generation);
        if is_current {
            self.mark_down(name);
        }
    }

    pub(super) fn process_removed(&mut self, name: &str) {
        self.mark_down(name);
        self.processes.remove(name);
        self.forget_steps_of(name);
        self.send_apps_if_changed();
        self.readiness.removed(name);
        self.write_ready_if_ready();
    }

    pub(super) fn processes_started(&mut self, names: Vec<String>) {
        self.readiness.expect(names);
        let inputs = self.inputs.clone();
        tokio::spawn(async move {
            tokio::time::sleep(REGISTRATION_DEADLINE).await;
            // The hub only goes away when the runner stops; then nothing waits any more.
            let _ = inputs.send(HubInput::RegistrationDeadline).await;
        });
        self.write_ready_if_ready();
    }

    pub(super) fn write_ready_if_ready(&mut self) {
        let Some(failed) = self.readiness.take_ready() else {
            return;
        };
        let content = serde_json::to_vec(&json!({ "failed": failed })).expect("JSON values always serialise");
        match write_atomically(&self.ready_file, &content) {
            Ok(()) if failed.is_empty() => eprintln!("aio-runner: ready"),
            Ok(()) => eprintln!("aio-runner: ready; failed to register: {}", failed.join(", ")),
            // The unlock service then answers "runner not ready" after its wait.
            Err(error) => eprintln!("aio-runner: cannot write {}: {error}", self.ready_file.display()),
        }
    }

    /// Dropping the link's outbox ends the process's writer, which stops the process; the
    /// supervisor then starts it again.
    pub(super) fn mark_down(&mut self, name: &str) {
        let Some(entry) = self.processes.get_mut(name) else {
            return;
        };
        if entry.link.take().is_none() {
            return;
        }
        self.fail_requests_of(name);
        self.screens.forget_asks_of(name);
    }

    pub(super) fn is_up(&self, name: &str) -> bool {
        self.processes
            .get(name)
            .and_then(|entry| entry.link.as_ref())
            .is_some_and(|link| link.registered)
    }

    /// Queues `envelope` for `name`. A process whose queue of 1000 is full has stopped
    /// reading, so it is restarted (SPEC 5.1).
    pub(super) fn deliver(&mut self, name: &str, envelope: Envelope) {
        let Some(link) = self.processes.get(name).and_then(|entry| entry.link.as_ref()) else {
            return;
        };
        match link.outbox.try_send(envelope) {
            Ok(()) => {}
            Err(TrySendError::Full(_)) => {
                eprintln!("aio-runner: {name} stopped reading its socket; restarting it");
                self.mark_down(name);
            }
            Err(TrySendError::Closed(_)) => self.mark_down(name),
        }
    }

    pub(super) fn app_entries(&self) -> Vec<AppEntry> {
        let mut apps: Vec<AppEntry> = self
            .processes
            .iter()
            .filter_map(|(name, entry)| {
                let app = entry.registration.as_ref()?.app.as_ref()?;
                Some(AppEntry {
                    name: name.clone(),
                    title: app.title.clone(),
                    glyph: app.glyph.clone(),
                    start: app.start.clone(),
                    badge: self.needs_user.is_waiting_in(name).then_some(NEEDS_USER_BADGE),
                })
            })
            .collect();
        apps.sort_by(|left, right| left.name.cmp(&right.name));
        apps
    }

    pub(super) fn send_apps_if_changed(&mut self) {
        let apps = self.app_entries();
        if apps == self.last_apps {
            return;
        }
        self.last_apps = apps.clone();
        let greeted: Vec<_> = self.clients.iter().filter(|(_, client)| client.greeted).map(|(id, _)| *id).collect();
        for connection in greeted {
            self.send_to_client(connection, RunnerMessage::Apps(AppsMessage { apps: apps.clone() }));
        }
    }
}
