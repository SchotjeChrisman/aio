//! The commands that open, mount, start and change the encrypted volume, built over `Host`.
//! Secrets go to cryptsetup on stdin with no trailing newline, never in argv (SPEC 2).

use std::path::Path;

use crate::host::{CommandOutput, Host};

/// The device-mapper name: the volume opens as /dev/mapper/aio.
pub const MAPPING: &str = "aio";
const MAPPED_DEVICE: &str = "/dev/mapper/aio";
/// Slot 0 holds the passphrase, slot 1 the recovery key.
pub const PASSPHRASE_SLOT: u8 = 0;
pub const RECOVERY_SLOT: u8 = 1;
const WRONG_KEY_EXIT_CODE: i32 = 2;
const WRONG_KEY_MESSAGE: &str = "No key available with this passphrase";

#[derive(Debug, PartialEq)]
pub enum KeyError {
    /// cryptsetup's exit code 2 together with its "No key available" message, and only that.
    WrongKey,
    Failed(String),
}

impl std::fmt::Display for KeyError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            KeyError::WrongKey => formatter.write_str("wrong passphrase or key"),
            KeyError::Failed(error) => formatter.write_str(error),
        }
    }
}

pub fn open(host: &dyn Host, image: &Path, passphrase: &[u8]) -> Result<(), KeyError> {
    let args = strings(&[
        "open",
        "--type",
        "luks2",
        "--key-file=-",
        &text(image),
        MAPPING,
    ]);
    run_with_key(host, &args, passphrase)
}

pub fn close(host: &dyn Host) -> Result<(), String> {
    run(host, "cryptsetup", &strings(&["close", MAPPING]), None).map(drop)
}

pub fn is_open(host: &dyn Host) -> bool {
    succeeds(host, "cryptsetup", &strings(&["status", MAPPING]))
}

pub fn mount(host: &dyn Host, data: &Path) -> Result<(), String> {
    run(host, "mount", &strings(&[MAPPED_DEVICE, &text(data)]), None).map(drop)
}

pub fn unmount(host: &dyn Host, data: &Path) -> Result<(), String> {
    run(host, "umount", &strings(&[&text(data)]), None).map(drop)
}

pub fn is_mounted(host: &dyn Host, data: &Path) -> bool {
    succeeds(host, "mountpoint", &strings(&["-q", &text(data)]))
}

pub fn start_unit(host: &dyn Host, unit: &str) -> Result<(), String> {
    run(host, "systemctl", &strings(&["start", unit]), None).map(drop)
}

pub fn stop_unit(host: &dyn Host, unit: &str) -> Result<(), String> {
    run(host, "systemctl", &strings(&["stop", unit]), None).map(drop)
}

pub fn chown(host: &dyn Host, path: &Path, uid: u32, gid: u32) -> Result<(), String> {
    run(
        host,
        "chown",
        &strings(&[&format!("{uid}:{gid}"), &text(path)]),
        None,
    )
    .map(drop)
}

/// Chowns a folder and everything in it; links are not followed (chown's default).
pub fn chown_tree(host: &dyn Host, path: &Path, uid: u32, gid: u32) -> Result<(), String> {
    run(
        host,
        "chown",
        &strings(&["-R", &format!("{uid}:{gid}"), &text(path)]),
        None,
    )
    .map(drop)
}

/// Bytes free on the file system holding `path`.
pub fn free_bytes(host: &dyn Host, path: &Path) -> Result<u64, String> {
    let output = run(
        host,
        "df",
        &strings(&["--output=avail", "-B1", &text(path)]),
        None,
    )?;
    output
        .stdout
        .lines()
        .nth(1)
        .and_then(|line| line.trim().parse().ok())
        .ok_or_else(|| {
            format!(
                "df printed no free space for {}: {:?}",
                path.display(),
                output.stdout
            )
        })
}

pub fn format(host: &dyn Host, image: &Path, passphrase: &[u8]) -> Result<(), KeyError> {
    let slot = PASSPHRASE_SLOT.to_string();
    let args = strings(&[
        "luksFormat",
        "--type",
        "luks2",
        "--batch-mode",
        "--key-slot",
        &slot,
        "--key-file=-",
        &text(image),
    ]);
    run_with_key(host, &args, passphrase)
}

/// Adds `new_key` in `slot`, unlocking with `existing_key`. Both go on stdin, one after the
/// other; `--keyfile-size` tells cryptsetup where the first ends.
pub fn add_key(
    host: &dyn Host,
    image: &Path,
    existing_key: &[u8],
    new_key: &[u8],
    slot: u8,
) -> Result<(), KeyError> {
    let keyfile_size = format!("--keyfile-size={}", existing_key.len());
    let slot = slot.to_string();
    let args = strings(&[
        "luksAddKey",
        "--new-key-slot",
        &slot,
        "--key-file=-",
        &keyfile_size,
        "--new-keyfile=-",
        &text(image),
    ]);
    run_with_key(host, &args, &[existing_key, new_key].concat())
}

pub fn test_key(host: &dyn Host, image: &Path, key: &[u8], slot: u8) -> Result<(), KeyError> {
    let slot = slot.to_string();
    let args = strings(&[
        "open",
        "--test-passphrase",
        "--key-slot",
        &slot,
        "--key-file=-",
        &text(image),
    ]);
    run_with_key(host, &args, key)
}

/// Empties `slot`, unlocking with `key` from another slot. An already empty slot is fine,
/// so a recovery cut short can run again.
pub fn kill_slot(host: &dyn Host, image: &Path, key: &[u8], slot: u8) -> Result<(), KeyError> {
    let slot_text = slot.to_string();
    let args = strings(&[
        "luksKillSlot",
        "--batch-mode",
        "--key-file=-",
        &text(image),
        &slot_text,
    ]);
    match run_with_key(host, &args, key) {
        Err(KeyError::Failed(error))
            if error.contains(&format!("Keyslot {slot} is not active")) =>
        {
            Ok(())
        }
        other => other,
    }
}

pub fn make_file_system(host: &dyn Host) -> Result<(), String> {
    run(host, "mkfs.ext4", &strings(&["-q", MAPPED_DEVICE]), None).map(drop)
}

/// After the image file has grown: the loop device, then the LUKS2 container, then ext4.
pub fn grow_to_image_size(
    host: &dyn Host,
    image: &Path,
    passphrase: &[u8],
) -> Result<(), KeyError> {
    let listing =
        run(host, "losetup", &strings(&["-j", &text(image)]), None).map_err(KeyError::Failed)?;
    let loop_device = listing
        .stdout
        .lines()
        .next()
        .and_then(|line| line.split(':').next())
        .filter(|device| device.starts_with("/dev/loop"))
        .ok_or_else(|| KeyError::Failed(format!("no loop device holds {}", image.display())))?;
    run(host, "losetup", &strings(&["-c", loop_device]), None).map_err(KeyError::Failed)?;
    run_with_key(
        host,
        &strings(&["resize", "--key-file=-", MAPPING]),
        passphrase,
    )?;
    run(host, "resize2fs", &strings(&[MAPPED_DEVICE]), None)
        .map_err(KeyError::Failed)
        .map(drop)
}

fn run_with_key(host: &dyn Host, args: &[String], key: &[u8]) -> Result<(), KeyError> {
    let output = host
        .run("cryptsetup", args, Some(key))
        .map_err(|error| KeyError::Failed(format!("cannot run cryptsetup: {error}")))?;
    if output.succeeded() {
        return Ok(());
    }
    if output.exit_code == Some(WRONG_KEY_EXIT_CODE) && output.stderr.contains(WRONG_KEY_MESSAGE) {
        return Err(KeyError::WrongKey);
    }
    Err(KeyError::Failed(failure("cryptsetup", args, &output)))
}

fn run(
    host: &dyn Host,
    program: &str,
    args: &[String],
    stdin: Option<&[u8]>,
) -> Result<CommandOutput, String> {
    let output = host
        .run(program, args, stdin)
        .map_err(|error| format!("cannot run {program}: {error}"))?;
    if output.succeeded() {
        Ok(output)
    } else {
        Err(failure(program, args, &output))
    }
}

fn succeeds(host: &dyn Host, program: &str, args: &[String]) -> bool {
    host.run(program, args, None)
        .is_ok_and(|output| output.succeeded())
}

fn failure(program: &str, args: &[String], output: &CommandOutput) -> String {
    let exit = output
        .exit_code
        .map_or("a signal".to_string(), |code| format!("exit code {code}"));
    format!(
        "{program} {} ended with {exit}: {}",
        args.first().map_or("", String::as_str),
        output.stderr.trim()
    )
}

fn strings(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|part| part.to_string()).collect()
}

fn text(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    use std::io;
    use std::sync::Mutex;

    use super::*;

    /// Program, arguments and stdin.
    type Call = (String, Vec<String>, Option<Vec<u8>>);

    /// Answers every command with one scripted output and remembers what it was asked.
    struct ScriptedHost {
        answer: CommandOutput,
        calls: Mutex<Vec<Call>>,
    }

    impl ScriptedHost {
        fn answering(exit_code: i32, stdout: &str, stderr: &str) -> Self {
            let answer = CommandOutput {
                exit_code: Some(exit_code),
                stdout: stdout.into(),
                stderr: stderr.into(),
            };
            Self {
                answer,
                calls: Mutex::new(Vec::new()),
            }
        }
    }

    impl Host for ScriptedHost {
        fn run(
            &self,
            program: &str,
            args: &[String],
            stdin: Option<&[u8]>,
        ) -> io::Result<CommandOutput> {
            self.calls.lock().unwrap().push((
                program.into(),
                args.to_vec(),
                stdin.map(<[u8]>::to_vec),
            ));
            Ok(self.answer.clone())
        }
    }

    #[test]
    fn the_passphrase_goes_on_stdin_without_newline_and_never_in_argv() {
        let host = ScriptedHost::answering(0, "", "");
        open(&host, Path::new("/srv/aio/volume.img"), b"secret words").unwrap();
        let calls = host.calls.lock().unwrap();
        let (program, args, stdin) = &calls[0];
        assert_eq!(program, "cryptsetup");
        assert_eq!(
            args,
            &strings(&[
                "open",
                "--type",
                "luks2",
                "--key-file=-",
                "/srv/aio/volume.img",
                "aio"
            ])
        );
        assert_eq!(stdin.as_deref(), Some(&b"secret words"[..]));
    }

    #[test]
    fn only_exit_code_2_with_the_message_is_a_wrong_passphrase() {
        let wrong = ScriptedHost::answering(2, "", "No key available with this passphrase.\n");
        assert_eq!(open(&wrong, Path::new("i"), b"x"), Err(KeyError::WrongKey));
        let other_message = ScriptedHost::answering(2, "", "Device aio already exists.\n");
        assert!(matches!(
            open(&other_message, Path::new("i"), b"x"),
            Err(KeyError::Failed(_))
        ));
        let other_code = ScriptedHost::answering(1, "", "No key available with this passphrase.\n");
        assert!(matches!(
            open(&other_code, Path::new("i"), b"x"),
            Err(KeyError::Failed(_))
        ));
    }

    #[test]
    fn add_key_sends_both_keys_and_where_the_first_ends() {
        let host = ScriptedHost::answering(0, "", "");
        add_key(&host, Path::new("i"), b"pass", b"RECOVERY", RECOVERY_SLOT).unwrap();
        let calls = host.calls.lock().unwrap();
        assert!(calls[0].1.contains(&"--keyfile-size=4".to_string()));
        assert_eq!(calls[0].2.as_deref(), Some(&b"passRECOVERY"[..]));
    }

    #[test]
    fn reads_free_space_from_df() {
        let host = ScriptedHost::answering(0, "    Avail\n12345678\n", "");
        assert_eq!(
            free_bytes(&host, Path::new("/srv/aio")).unwrap(),
            12_345_678
        );
        assert!(free_bytes(&ScriptedHost::answering(0, "Avail\n", ""), Path::new("/")).is_err());
    }

    #[test]
    fn an_already_empty_slot_counts_as_killed() {
        let host = ScriptedHost::answering(1, "", "Keyslot 0 is not active.\n");
        assert_eq!(kill_slot(&host, Path::new("i"), b"k", 0), Ok(()));
    }
}
