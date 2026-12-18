use std::path::{Path, PathBuf};

/// An app's data folder under the system's temporary folder, removed when dropped. The
/// copy is a file, not an in-memory database, because WAL needs one (SPEC 5.6).
pub struct TempDataDir(PathBuf);

impl TempDataDir {
    pub fn new() -> Self {
        let path = std::env::temp_dir().join(format!("aio-app-{}", uuid::Uuid::now_v7()));
        std::fs::create_dir_all(&path).expect("a temporary data folder");
        TempDataDir(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Default for TempDataDir {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for TempDataDir {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_dir_all(&self.0) {
            eprintln!("aio-app: could not remove {}: {error}", self.0.display());
        }
    }
}
