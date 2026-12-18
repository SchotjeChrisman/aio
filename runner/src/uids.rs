//! `runner/uids.json`: the numeric uid each process runs as when the runner is root (SPEC 1).
//! A uid is given on a process's first start and kept for good; a manifest cannot choose it.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;

const FIRST_UID: u32 = 20000;

pub fn running_as_root() -> bool {
    // /proc/self belongs to the effective uid; std has no geteuid.
    fs::metadata("/proc/self").is_ok_and(|metadata| metadata.uid() == 0)
}

pub struct UidMap {
    file: PathBuf,
    uids: BTreeMap<String, u32>,
}

impl UidMap {
    pub fn load(file: PathBuf) -> io::Result<Self> {
        let uids = match fs::read(&file) {
            Ok(content) => serde_json::from_slice(&content)
                .map_err(|error| io::Error::new(ErrorKind::InvalidData, format!("{}: {error}", file.display())))?,
            Err(error) if error.kind() == ErrorKind::NotFound => BTreeMap::new(),
            Err(error) => return Err(error),
        };
        Ok(Self { file, uids })
    }

    pub fn uid_for(&mut self, process: &str) -> io::Result<u32> {
        if let Some(uid) = self.uids.get(process) {
            return Ok(*uid);
        }
        let uid = self.uids.values().max().map_or(FIRST_UID, |highest| highest + 1);
        self.uids.insert(process.to_owned(), uid);
        self.save()?;
        Ok(uid)
    }

    /// Written to a temporary file, fsynced and renamed, so a crash leaves the old or the
    /// new map, never half of one (SPEC 1, durability).
    fn save(&self) -> io::Result<()> {
        let temporary = self.file.with_extension("json.tmp");
        let mut file = File::create(&temporary)?;
        file.write_all(&serde_json::to_vec_pretty(&self.uids).expect("a map of uids always serialises"))?;
        file.sync_all()?;
        fs::rename(&temporary, &self.file)?;
        if let Some(folder) = self.file.parent() {
            File::open(folder)?.sync_all()?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gives_each_process_its_own_uid_and_keeps_it() {
        let folder = std::env::temp_dir().join(format!("aio-uids-{}", uuid::Uuid::now_v7()));
        fs::create_dir_all(&folder).unwrap();
        let file = folder.join("uids.json");
        let mut uids = UidMap::load(file.clone()).unwrap();
        assert_eq!(uids.uid_for("app-mail").unwrap(), FIRST_UID);
        assert_eq!(uids.uid_for("conn-proton").unwrap(), FIRST_UID + 1);
        assert_eq!(uids.uid_for("app-mail").unwrap(), FIRST_UID);
        let mut reloaded = UidMap::load(file).unwrap();
        assert_eq!(reloaded.uid_for("conn-proton").unwrap(), FIRST_UID + 1);
        fs::remove_dir_all(folder).unwrap();
    }
}
