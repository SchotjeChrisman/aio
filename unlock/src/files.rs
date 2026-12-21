//! Plain files written the durable way (SPEC 1): a temporary file, fsync, rename, fsync of the
//! folder, so a crash leaves either the old file or the new one.

use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

use serde::Serialize;
use serde::de::DeserializeOwned;

/// Readable by anyone: the shared folder holds nothing secret (SPEC 1).
pub const PUBLIC: u32 = 0o644;
pub const PRIVATE: u32 = 0o600;

pub fn write_atomically(path: &Path, bytes: &[u8], mode: u32) -> io::Result<()> {
    let folder = path
        .parent()
        .filter(|folder| !folder.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::other(format!("{} has no file name", path.display())))?;
    let temporary = folder.join(format!(".{}.new", name.to_string_lossy()));
    let _ = std::fs::remove_file(&temporary);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(mode)
        .open(&temporary)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    std::fs::rename(&temporary, path)?;
    File::open(folder)?.sync_all()
}

pub fn write_json(path: &Path, value: &impl Serialize, mode: u32) -> io::Result<()> {
    let mut bytes = serde_json::to_vec_pretty(value).map_err(io::Error::other)?;
    bytes.push(b'\n');
    write_atomically(path, &bytes, mode)
}

/// A missing file reads as the default; a broken one is an error, never silently replaced.
pub fn read_json<T: DeserializeOwned + Default>(path: &Path) -> Result<T, String> {
    match std::fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map_err(|error| format!("{} is not valid: {error}", path.display())),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(T::default()),
        Err(error) => Err(format!("cannot read {}: {error}", path.display())),
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    #[test]
    fn replaces_the_file_with_the_given_mode_and_leaves_no_temporary() {
        let folder = std::env::temp_dir().join(format!("aio-unlock-files-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("devices.json");
        write_atomically(&path, b"old", PUBLIC).unwrap();
        write_json(&path, &vec!["new"], PRIVATE).unwrap();
        assert_eq!(read_json::<Vec<String>>(&path).unwrap(), vec!["new"]);
        assert_eq!(
            std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            PRIVATE
        );
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1);
        assert_eq!(
            read_json::<Vec<String>>(&folder.join("missing.json")).unwrap(),
            Vec::<String>::new()
        );
        std::fs::write(&path, "{broken").unwrap();
        assert!(read_json::<Vec<String>>(&path).is_err());
        std::fs::remove_dir_all(folder).unwrap();
    }
}
