//! The paired-device list, devices.json (SPEC 3). The unlock service is its only writer; the
//! runner and this service's own TLS check read it.

use std::collections::HashSet;
use std::io;
use std::path::PathBuf;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tokio::sync::watch;

use crate::files;

/// Fingerprints allowed through the mutual-TLS handshake.
pub type ActiveDevices = Arc<HashSet<String>>;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DeviceState {
    Active,
    /// Paired with a later-device code, not yet confirmed on a paired device.
    Waiting,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Device {
    pub name: String,
    pub fingerprint: String,
    pub state: DeviceState,
    /// RFC 3339 UTC.
    pub added: String,
}

pub struct DeviceList {
    path: PathBuf,
    devices: Vec<Device>,
    active: watch::Sender<ActiveDevices>,
}

impl DeviceList {
    pub fn load(path: PathBuf) -> Result<Self, String> {
        let devices: Vec<Device> = files::read_json(&path)?;
        let (active, _) = watch::channel(active_fingerprints(&devices));
        Ok(Self {
            path,
            devices,
            active,
        })
    }

    pub fn watch_active(&self) -> watch::Receiver<ActiveDevices> {
        self.active.subscribe()
    }

    pub fn all(&self) -> &[Device] {
        &self.devices
    }

    pub fn find(&self, fingerprint: &str) -> Option<&Device> {
        self.devices
            .iter()
            .find(|device| device.fingerprint == fingerprint)
    }

    pub fn add(&mut self, device: Device) -> io::Result<()> {
        self.change(|devices| devices.push(device))
    }

    /// Makes a waiting device active. False when there is no such device.
    pub fn confirm(&mut self, fingerprint: &str) -> io::Result<bool> {
        if self.find(fingerprint).is_none() {
            return Ok(false);
        }
        self.change(|devices| {
            devices
                .iter_mut()
                .filter(|device| device.fingerprint == fingerprint)
                .for_each(|device| {
                    device.state = DeviceState::Active;
                })
        })?;
        Ok(true)
    }

    /// False when there is no such device.
    pub fn remove(&mut self, fingerprint: &str) -> io::Result<bool> {
        if self.find(fingerprint).is_none() {
            return Ok(false);
        }
        self.change(|devices| devices.retain(|device| device.fingerprint != fingerprint))?;
        Ok(true)
    }

    /// Drops the device only if it is still waiting: a confirmed one stays.
    pub fn remove_waiting(&mut self, fingerprint: &str) -> io::Result<()> {
        if self
            .find(fingerprint)
            .is_some_and(|device| device.state == DeviceState::Waiting)
        {
            self.remove(fingerprint)?;
        }
        Ok(())
    }

    pub fn remove_all_waiting(&mut self) -> io::Result<()> {
        if self
            .devices
            .iter()
            .any(|device| device.state == DeviceState::Waiting)
        {
            self.change(|devices| devices.retain(|device| device.state == DeviceState::Active))?;
        }
        Ok(())
    }

    /// The file is written before memory changes, so a failed write changes nothing.
    fn change(&mut self, edit: impl FnOnce(&mut Vec<Device>)) -> io::Result<()> {
        let mut devices = self.devices.clone();
        edit(&mut devices);
        files::write_json(&self.path, &devices, files::PUBLIC)?;
        self.active.send_replace(active_fingerprints(&devices));
        self.devices = devices;
        Ok(())
    }
}

fn active_fingerprints(devices: &[Device]) -> ActiveDevices {
    Arc::new(
        devices
            .iter()
            .filter(|device| device.state == DeviceState::Active)
            .map(|device| device.fingerprint.to_lowercase())
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device(fingerprint: &str, state: DeviceState) -> Device {
        Device {
            name: "phone".into(),
            fingerprint: fingerprint.into(),
            state,
            added: "2026-12-21T00:00:00Z".into(),
        }
    }

    #[test]
    fn only_active_devices_pass_and_changes_reach_the_file() {
        let path =
            std::env::temp_dir().join(format!("aio-unlock-devices-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let mut list = DeviceList::load(path.clone()).unwrap();
        let active = list.watch_active();
        list.add(device("aa", DeviceState::Active)).unwrap();
        list.add(device("bb", DeviceState::Waiting)).unwrap();
        assert_eq!(*active.borrow().clone(), HashSet::from(["aa".to_string()]));

        assert!(list.confirm("bb").unwrap());
        list.remove_waiting("bb").unwrap();
        assert!(
            active.borrow().contains("bb"),
            "a confirmed device is not dropped as waiting"
        );
        assert!(list.remove("aa").unwrap());
        assert!(!list.remove("aa").unwrap());

        let reloaded = DeviceList::load(path.clone()).unwrap();
        assert_eq!(reloaded.all(), &[device("bb", DeviceState::Active)]);
        std::fs::remove_file(path).unwrap();
    }
}
