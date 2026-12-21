//! The console commands, run by root on the host (SPEC 2): setup, pair-code, recover and
//! grow. Each takes its secrets as arguments; main.rs asks for them on the terminal.

use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, IsTerminal, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::Path;
use std::process::Command;
use std::time::SystemTime;

use crate::attempts::Attempts;
use crate::host::Host;
use crate::pairing::{CodeKind, PairingCode};
use crate::settings::{Limits, Paths};
use crate::tls::ServerIdentity;
use crate::unlock::AIO_HOST_ID;
use crate::volume::{self, KeyError, PASSPHRASE_SLOT, RECOVERY_SLOT};
use crate::{certificate, console_code, crypto, files, utc};

/// 32 base32 characters: 160 bits.
const RECOVERY_KEY_CHARS: usize = 32;
const RECOVERY_KEY_GROUP: usize = 4;

/// Each container's folders on the volume and their owners on the host (SPEC 1). The
/// bridge-socket folder is setgid, so what Bridge makes in it takes the folder's group, the
/// one conn-proton reaches it by.
const VOLUME_FOLDERS: [(&str, u32, u32, u32); 7] = [
    ("aio", AIO_HOST_ID, AIO_HOST_ID, 0o700),
    ("outside/bridge", 300_000, 300_000, 0o700),
    ("bridge-socket", 300_000, 600_001, 0o2770),
    ("outside/signal-cli", 400_000, 400_000, 0o700),
    ("outside/radicale", 500_000, 500_000, 0o700),
    ("signal-socket", 400_000, 600_000, 0o770),
    ("container-logs", 0, 0, 0o700),
];

pub struct SetupReport {
    /// Shown once, in groups of four.
    pub recovery_key: String,
    pub code: IssuedCode,
}

pub struct IssuedCode {
    pub code: String,
    pub expires_at: String,
    pub server_fingerprint: String,
}

/// Makes the image, its passphrase and recovery key slots, the file system and its folders,
/// the server certificate, and a first-device code. A failure removes the image again, so
/// setup can simply run again.
pub fn setup(
    paths: &Paths,
    image_bytes: u64,
    host: &dyn Host,
    passphrase: &[u8],
    now: SystemTime,
) -> Result<SetupReport, String> {
    if paths.image.exists() {
        return Err(format!(
            "{} already exists; setup runs once",
            paths.image.display()
        ));
    }
    create_sparse_image(&paths.image, image_bytes)
        .map_err(|error| format!("cannot make {}: {error}", paths.image.display()))?;
    let recovery_key = crypto::random_base32::<RECOVERY_KEY_CHARS>();
    if let Err(error) = prepare_volume(paths, host, passphrase, recovery_key.as_bytes()) {
        undo_prepare(paths, host);
        return Err(error);
    }
    ensure_server_identity(paths, now)?;
    ensure_shared_lists(paths)?;
    let code = issue_first_device_code(paths, now)?;
    Ok(SetupReport {
        recovery_key: grouped(&recovery_key),
        code,
    })
}

fn create_sparse_image(image: &Path, bytes: u64) -> io::Result<()> {
    if let Some(folder) = image.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(files::PRIVATE)
        .open(image)?;
    file.set_len(bytes)?;
    file.sync_all()
}

fn prepare_volume(
    paths: &Paths,
    host: &dyn Host,
    passphrase: &[u8],
    recovery_key: &[u8],
) -> Result<(), String> {
    let key_error = |step: &'static str| move |error: KeyError| format!("{step}: {error}");
    volume::format(host, &paths.image, passphrase)
        .map_err(key_error("cannot format the volume"))?;
    volume::add_key(host, &paths.image, passphrase, recovery_key, RECOVERY_SLOT)
        .map_err(key_error("cannot add the recovery key"))?;
    volume::open(host, &paths.image, passphrase)
        .map_err(key_error("cannot open the new volume"))?;
    volume::make_file_system(host)?;
    std::fs::create_dir_all(&paths.data)
        .map_err(|error| format!("cannot make {}: {error}", paths.data.display()))?;
    volume::mount(host, &paths.data)?;
    make_volume_folders(paths, host)?;
    volume::unmount(host, &paths.data)?;
    volume::close(host)
}

fn make_volume_folders(paths: &Paths, host: &dyn Host) -> Result<(), String> {
    for (relative, uid, gid, mode) in VOLUME_FOLDERS {
        let folder = paths.data.join(relative);
        let cannot = |error: io::Error| format!("cannot make {}: {error}", folder.display());
        std::fs::create_dir_all(&folder).map_err(cannot)?;
        volume::chown(host, &folder, uid, gid)?;
        // After the chown, which may clear the setgid bit.
        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(mode)).map_err(cannot)?;
    }
    Ok(())
}

fn undo_prepare(paths: &Paths, host: &dyn Host) {
    if volume::is_mounted(host, &paths.data) {
        let _ =
            volume::unmount(host, &paths.data).map_err(|error| eprintln!("aio-unlock: {error}"));
    }
    if volume::is_open(host) {
        let _ = volume::close(host).map_err(|error| eprintln!("aio-unlock: {error}"));
    }
    if let Err(error) = std::fs::remove_file(&paths.image) {
        eprintln!(
            "aio-unlock: cannot remove the half-made {}: {error}",
            paths.image.display()
        );
    }
}

/// Keeps an existing certificate: paired devices have pinned it.
fn ensure_server_identity(paths: &Paths, now: SystemTime) -> Result<(), String> {
    if paths.server_key_file().exists() && paths.server_certificate_file().exists() {
        return Ok(());
    }
    let made = certificate::make(now)
        .map_err(|error| format!("cannot make the server certificate: {error}"))?;
    let write = |path: &Path, text: &str, mode| -> Result<(), String> {
        let folder = path.parent().expect("files live in a folder");
        std::fs::create_dir_all(folder)
            .map_err(|error| format!("cannot make {}: {error}", folder.display()))?;
        files::write_atomically(path, text.as_bytes(), mode)
            .map_err(|error| format!("cannot write {}: {error}", path.display()))
    };
    write(&paths.server_key_file(), &made.key_pem, files::PRIVATE)?;
    write(
        &paths.server_certificate_file(),
        &made.certificate_pem,
        files::PUBLIC,
    )
}

/// The runner reads devices.json from the start, so it exists even before any pairing.
fn ensure_shared_lists(paths: &Paths) -> Result<(), String> {
    for path in [paths.devices_file(), paths.failed_file()] {
        if !path.exists() {
            files::write_json(&path, &Vec::<serde_json::Value>::new(), files::PUBLIC)
                .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
        }
    }
    Ok(())
}

/// `aio-unlock pair-code`: a first-device code at any time. The running service takes it
/// over within a tick; one not running yet takes it when it starts.
pub fn issue_first_device_code(paths: &Paths, now: SystemTime) -> Result<IssuedCode, String> {
    let identity = ServerIdentity::load(&paths.server_certificate_file(), &paths.server_key_file())
        .map_err(|error| format!("{error}; run aio-unlock setup first"))?;
    let code = PairingCode::random(
        CodeKind::FirstDevice,
        now,
        Limits::default().first_device_code_lifetime,
    );
    let file = paths.first_device_code_file();
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&paths.run_dir)
        .map_err(|error| format!("cannot make {}: {error}", paths.run_dir.display()))?;
    console_code::write(&file, &code)
        .map_err(|error| format!("cannot write {}: {error}", file.display()))?;
    Ok(IssuedCode {
        code: code.code,
        expires_at: utc::rfc3339(code.expires_at),
        server_fingerprint: identity.fingerprint(),
    })
}

/// `aio-unlock recover`: replaces the passphrase, proven by the recovery key. The wait after
/// wrong passphrases starts over (spec choice: root at the console has shown the key).
pub fn recover(
    paths: &Paths,
    host: &dyn Host,
    typed_recovery_key: &str,
    new_passphrase: &[u8],
) -> Result<(), String> {
    let recovery_key = normalized_recovery_key(typed_recovery_key);
    let key_error = |step: &'static str| {
        move |error: KeyError| match error {
            KeyError::WrongKey => "wrong recovery key".to_string(),
            KeyError::Failed(error) => format!("{step}: {error}"),
        }
    };
    volume::test_key(host, &paths.image, recovery_key.as_bytes(), RECOVERY_SLOT)
        .map_err(key_error("cannot check the recovery key"))?;
    volume::kill_slot(host, &paths.image, recovery_key.as_bytes(), PASSPHRASE_SLOT)
        .map_err(key_error("cannot remove the old passphrase"))?;
    volume::add_key(
        host,
        &paths.image,
        recovery_key.as_bytes(),
        new_passphrase,
        PASSPHRASE_SLOT,
    )
    .map_err(key_error("cannot add the new passphrase"))?;
    files::write_json(&paths.attempts_file(), &Attempts::default(), files::PRIVATE)
        .map_err(|error| format!("cannot reset {}: {error}", paths.attempts_file().display()))
}

/// `aio-unlock grow <size>`: the image, then the loop device, LUKS2 container and file
/// system. Only while unlocked, and only larger.
pub fn grow(
    paths: &Paths,
    host: &dyn Host,
    image_bytes: u64,
    passphrase: &[u8],
) -> Result<(), String> {
    if !volume::is_open(host) {
        return Err("the volume is locked; unlock it first".into());
    }
    let image = OpenOptions::new()
        .write(true)
        .open(&paths.image)
        .map_err(|error| format!("cannot open {}: {error}", paths.image.display()))?;
    let current = image.metadata().map_err(|error| error.to_string())?.len();
    if image_bytes <= current {
        return Err(format!(
            "the image is already {current} bytes; grow only makes it larger"
        ));
    }
    image
        .set_len(image_bytes)
        .and_then(|()| image.sync_all())
        .map_err(|error| format!("cannot grow the image: {error}"))?;
    volume::grow_to_image_size(host, &paths.image, passphrase).map_err(|error| match error {
        KeyError::WrongKey => {
            "wrong passphrase; the image is larger, run grow again with the right one".to_string()
        }
        KeyError::Failed(error) => error,
    })
}

/// Typing back the key forgives case, spaces and the dashes between groups.
fn normalized_recovery_key(typed: &str) -> String {
    typed
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

fn grouped(key: &str) -> String {
    key.as_bytes()
        .chunks(RECOVERY_KEY_GROUP)
        .map(|group| String::from_utf8_lossy(group))
        .collect::<Vec<_>>()
        .join("-")
}

/// Reads one line from the terminal without echo. The newline is not part of the secret,
/// the same at setup and unlock.
pub fn read_secret(prompt: &str) -> Result<String, String> {
    eprint!("{prompt}");
    io::stderr().flush().ok();
    let hide = io::stdin().is_terminal();
    if hide {
        set_terminal_echo(false);
    }
    let mut line = String::new();
    let read = io::stdin().lock().read_line(&mut line);
    if hide {
        set_terminal_echo(true);
        eprintln!();
    }
    read.map_err(|error| format!("cannot read from the terminal: {error}"))?;
    Ok(line
        .strip_suffix('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .unwrap_or(&line)
        .to_string())
}

/// Asks twice; both must match and not be empty.
pub fn read_new_passphrase() -> Result<String, String> {
    let first = read_secret("New passphrase: ")?;
    if first.is_empty() {
        return Err("the passphrase is empty".into());
    }
    if read_secret("Again: ")? != first {
        return Err("the two passphrases differ".into());
    }
    Ok(first)
}

fn set_terminal_echo(on: bool) {
    let setting = if on { "echo" } else { "-echo" };
    let tty = File::open("/dev/tty");
    if let Ok(tty) = tty
        && let Err(error) = Command::new("stty").arg(setting).stdin(tty).status()
    {
        eprintln!("aio-unlock: cannot change the terminal's echo: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovery_keys_show_in_groups_and_read_back_forgivingly() {
        assert_eq!(grouped("ABCDEFGH"), "ABCD-EFGH");
        assert_eq!(normalized_recovery_key(" abcd-EFGH \n"), "ABCDEFGH");
    }
}
