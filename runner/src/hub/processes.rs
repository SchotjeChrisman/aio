//! Processes coming and going, delivering envelopes to them, and the apps list clients see.

use aio_protocol::envelope::Envelope;
use aio_protocol::link::{AppEntry, AppsMessage, RunnerMessage};
use aio_protocol::process::Manifest;
use tokio::sync::mpsc;
use tokio::sync::mpsc::error::TrySendError;

use super::{Hub, ProcessEntry, ProcessLink};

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
        self.send_apps_if_changed();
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
                    badge: None,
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
