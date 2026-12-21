//! `aio-unlock install <folder>` (SPEC 5.2): puts a process folder into `processes/` on the
//! open volume. The folder is copied into `processes/.staging/`, chowned to the AIO
//! container's root and renamed into place, so the runner never starts a half-copied binary.

use std::fs::{self, File};
use std::io;
use std::path::Path;

use crate::host::Host;
use crate::settings::Paths;
use crate::unlock::AIO_HOST_ID;
use crate::volume;

const MANIFEST_FILE: &str = "manifest.json";
const STAGING_FOLDER: &str = ".staging";

/// Installs or replaces the process named by the folder's name, and returns that name.
pub fn install(paths: &Paths, host: &dyn Host, folder: &Path) -> Result<String, String> {
    let name = checked_process_name(folder)?;
    if !volume::is_mounted(host, &paths.data) {
        return Err("the volume is locked; unlock it first".into());
    }
    let processes = paths.processes_dir();
    let staging = processes.join(STAGING_FOLDER);
    make_runner_folder(host, &staging)?;
    make_runner_folder(host, &processes)?;

    let staged = staging.join(&name);
    let replaced = staging.join(format!("{name}.old"));
    remove_leftover(&staged)?;
    remove_leftover(&replaced)?;
    copy_tree(folder, &staged).map_err(|error| {
        format!(
            "cannot copy {} into {}: {error}",
            folder.display(),
            staging.display()
        )
    })?;
    volume::chown_tree(host, &staged, AIO_HOST_ID, AIO_HOST_ID)?;

    let installed = processes.join(&name);
    let is_update = installed.exists();
    let cannot_rename = |error: io::Error| format!("cannot put {name} into place: {error}");
    if is_update {
        fs::rename(&installed, &replaced).map_err(cannot_rename)?;
    }
    fs::rename(&staged, &installed).map_err(cannot_rename)?;
    if is_update {
        fs::remove_dir_all(&replaced)
            .map_err(|error| format!("cannot remove {}: {error}", replaced.display()))?;
    }
    Ok(name)
}

/// The process name is the folder's name (SPEC 5.2); its manifest must say the same, since
/// the runner refuses a process that registers under another name.
fn checked_process_name(folder: &Path) -> Result<String, String> {
    let name = folder
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.starts_with('.'))
        .ok_or_else(|| format!("{} is not a process folder name", folder.display()))?;
    let manifest_file = folder.join(MANIFEST_FILE);
    let manifest: serde_json::Value = fs::read(&manifest_file)
        .map_err(|error| error.to_string())
        .and_then(|bytes| serde_json::from_slice(&bytes).map_err(|error| error.to_string()))
        .map_err(|error| format!("cannot read {}: {error}", manifest_file.display()))?;
    if manifest["name"].as_str() != Some(name) {
        return Err(format!(
            "{} names {}, not the folder's name {name}",
            manifest_file.display(),
            manifest["name"]
        ));
    }
    Ok(name.to_string())
}

/// Owned by the AIO container's root, so the runner can rename inside it.
fn make_runner_folder(host: &dyn Host, folder: &Path) -> Result<(), String> {
    fs::create_dir_all(folder)
        .map_err(|error| format!("cannot make {}: {error}", folder.display()))?;
    volume::chown(host, folder, AIO_HOST_ID, AIO_HOST_ID)
}

/// What an interrupted install left behind.
fn remove_leftover(path: &Path) -> Result<(), String> {
    match fs::remove_dir_all(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => {
            Err(format!("cannot remove {}: {error}", path.display()))
        }
        _ => Ok(()),
    }
}

/// Files and folders only: a link could point the runner at anything on the host. Each file
/// is synced, so the rename never puts an empty binary into place after a crash.
fn copy_tree(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        let kind = entry.file_type()?;
        if kind.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else if kind.is_file() {
            fs::copy(entry.path(), &target)?;
            File::open(&target)?.sync_all()?;
        } else {
            return Err(io::Error::other(format!(
                "{} is neither a file nor a folder",
                entry.path().display()
            )));
        }
    }
    File::open(to)?.sync_all()
}
