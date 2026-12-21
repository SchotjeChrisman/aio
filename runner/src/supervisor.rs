//! Watches `processes/` and keeps one runner task per process folder: new folders start,
//! removed ones stop, replaced ones restart, all without a runner restart (Rule 8).

use std::collections::HashMap;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use aio_protocol::process::{Manifest, ProcessKind};
use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;

use crate::hub::HubInput;
use crate::manifest_check::check_manifest;
use crate::process_runner::{self, ProcessSpec};
use crate::settings::Settings;
use crate::uids::{UidMap, running_as_root};

// ponytail: polls the folder every 2 s; inotify if a 2 s delay before an install starts
// ever matters.
const SCAN_INTERVAL: Duration = Duration::from_secs(2);

/// Changes when a folder is replaced (a rename gives a new inode) or its manifest edited.
#[derive(Debug, Clone, PartialEq)]
struct FolderIdentity {
    inode: u64,
    manifest_modified: Option<SystemTime>,
}

struct Found {
    identity: FolderIdentity,
    manifest: Result<Manifest, String>,
}

struct Supervised {
    identity: FolderIdentity,
    stop: watch::Sender<bool>,
    task: JoinHandle<()>,
}

pub async fn supervise(settings: Arc<Settings>, hub: mpsc::Sender<HubInput>) {
    let mut uids = if running_as_root() {
        match UidMap::load(settings.uids_file()) {
            Ok(uids) => Some(uids),
            Err(error) => {
                eprintln!("aio-runner: cannot read the uid map, so no process can start: {error}");
                return;
            }
        }
    } else {
        eprintln!("aio-runner: not running as root, so processes run as the runner's own user");
        None
    };
    let mut running: HashMap<String, Supervised> = HashMap::new();
    let mut reported: HashMap<String, FolderIdentity> = HashMap::new();
    let mut has_named_first_starts = false;
    loop {
        if let Some(found) = scan(&settings.processes_dir()) {
            let names: Vec<String> = running.keys().cloned().collect();
            for name in names {
                let current = found.get(&name).map(|found| &found.identity);
                if current != Some(&running[&name].identity) {
                    stop(running.remove(&name).expect("name came from running")).await;
                    if current.is_none() {
                        eprintln!("aio-runner: {name} was removed");
                        // The hub only goes away when the runner stops.
                        let _ = hub.send(HubInput::ProcessRemoved { name }).await;
                    }
                }
            }
            for (name, found) in found {
                if running.contains_key(&name) {
                    continue;
                }
                match start(&settings, &name, found.manifest, uids.as_mut(), &hub) {
                    Ok((stop, task)) => {
                        running.insert(name.clone(), Supervised { identity: found.identity, stop, task });
                        reported.remove(&name);
                    }
                    Err(why) => {
                        if reported.get(&name) != Some(&found.identity) {
                            eprintln!("aio-runner: not starting {name}: {why}");
                            reported.insert(name, found.identity);
                        }
                    }
                }
            }
            if !has_named_first_starts {
                has_named_first_starts = true;
                let names = running.keys().cloned().collect();
                // The hub only goes away when the runner stops.
                let _ = hub.send(HubInput::ProcessesStarted { names }).await;
            }
        }
        tokio::time::sleep(SCAN_INTERVAL).await;
    }
}

fn start(
    settings: &Settings,
    name: &str,
    manifest: Result<Manifest, String>,
    uids: Option<&mut UidMap>,
    hub: &mpsc::Sender<HubInput>,
) -> Result<(watch::Sender<bool>, JoinHandle<()>), String> {
    let manifest = manifest?;
    check_manifest(name, &manifest)?;
    let uid = uids.map(|uids| uids.uid_for(name)).transpose().map_err(|error| format!("no uid: {error}"))?;
    let data = match manifest.kind {
        ProcessKind::App => settings.data.join("apps").join(name),
        ProcessKind::Connector => settings.data.join("connectors").join(name),
        ProcessKind::Agent => settings.data.join("agent"),
        ProcessKind::Search => settings.data.join("search"),
    };
    let spec = ProcessSpec {
        name: name.to_owned(),
        folder: settings.processes_dir().join(name),
        socket: settings.run.join(format!("{name}.sock")),
        data,
        uid,
        gid: settings.process_groups.get(name).copied(),
        manifest,
    };
    let (stop, stopped) = watch::channel(false);
    let task = tokio::spawn(process_runner::keep_running(spec, stopped, hub.clone()));
    eprintln!("aio-runner: started supervising {name}");
    Ok((stop, task))
}

async fn stop(supervised: Supervised) {
    // The task may have ended already; then there is nobody to tell.
    let _ = supervised.stop.send(true);
    if let Err(error) = supervised.task.await {
        eprintln!("aio-runner: a process task ended badly: {error}");
    }
}

/// Every process folder with a manifest; None when the folder cannot be read, so a passing
/// error stops nothing.
fn scan(processes: &Path) -> Option<HashMap<String, Found>> {
    let entries = match fs::read_dir(processes) {
        Ok(entries) => entries,
        Err(error) => {
            eprintln!("aio-runner: cannot read {}: {error}", processes.display());
            return None;
        }
    };
    let mut found = HashMap::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        // `.staging` holds installs that are not in place yet.
        if name.starts_with('.') {
            continue;
        }
        let Ok(metadata) = entry.metadata() else { continue };
        let manifest_file = entry.path().join("manifest.json");
        let Ok(manifest_metadata) = fs::metadata(&manifest_file) else { continue };
        if !metadata.is_dir() {
            continue;
        }
        let identity = FolderIdentity { inode: metadata.ino(), manifest_modified: manifest_metadata.modified().ok() };
        let manifest = fs::read(&manifest_file)
            .map_err(|error| error.to_string())
            .and_then(|content| serde_json::from_slice(&content).map_err(|error| format!("bad manifest.json: {error}")));
        found.insert(name, Found { identity, manifest });
    }
    Some(found)
}
