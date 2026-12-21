//! The console commands against the stand-in host: what setup and recover ask cryptsetup
//! and the file system for.

mod support;

use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use aio_unlock::{console, install};
use support::{FakeHost, PASSPHRASE, World};

#[test]
fn setup_makes_the_volume_its_folders_the_certificate_and_a_code() {
    let world = World::new();
    std::fs::remove_file(world.paths.server_certificate_file()).unwrap();
    std::fs::remove_file(world.paths.devices_file()).unwrap();
    let host = world.host();
    let report = console::setup(
        &world.paths,
        1 << 20,
        &host,
        PASSPHRASE.as_bytes(),
        SystemTime::now(),
    )
    .unwrap();

    let image = std::fs::metadata(&world.paths.image).unwrap();
    assert_eq!(image.len(), 1 << 20);
    assert_eq!(image.blocks(), 0, "the image is sparse");
    let recovery_key: String = report.recovery_key.chars().filter(|c| *c != '-').collect();
    assert_eq!(
        (recovery_key.len(), report.recovery_key.matches('-').count()),
        (32, 7)
    );

    let cryptsetup = host.calls_to("cryptsetup");
    assert_eq!(cryptsetup[0].0[0], "luksFormat");
    assert_eq!(cryptsetup[0].1.as_deref(), Some(PASSPHRASE.as_bytes()));
    assert_eq!(cryptsetup[1].0[0], "luksAddKey");
    assert_eq!(
        cryptsetup[1].1.as_deref(),
        Some(format!("{PASSPHRASE}{recovery_key}").as_bytes())
    );
    assert!(
        cryptsetup[1]
            .0
            .contains(&format!("--keyfile-size={}", PASSPHRASE.len()))
    );
    let commands = host.commands();
    let data = world.paths.data.display();
    for expected in [
        "mkfs.ext4 -q /dev/mapper/aio".to_string(),
        format!("chown 200000:200000 {data}/aio"),
        format!("chown 400000:600000 {data}/signal-socket"),
        format!("chown 300000:600001 {data}/bridge-socket"),
        format!("umount {data}"),
        "cryptsetup close aio".to_string(),
    ] {
        assert!(
            commands.contains(&expected),
            "{expected} not in {commands:#?}"
        );
    }

    let bridge_socket = std::fs::metadata(world.paths.data.join("bridge-socket")).unwrap();
    assert_eq!(
        bridge_socket.mode() & 0o7777,
        0o2770,
        "setgid, so Bridge's files take the folder's group"
    );

    assert!(world.paths.server_certificate_file().exists());
    assert_eq!(
        world.read_json(world.paths.devices_file()),
        serde_json::json!([])
    );
    assert_eq!(report.code.code.len(), 10);
    assert!(
        world.paths.first_device_code_file().exists()
            && world
                .paths
                .first_device_code_file()
                .starts_with(&world.paths.run_dir),
        "the service takes the code over from the in-memory run folder"
    );
    assert!(
        console::setup(
            &world.paths,
            1 << 20,
            &host,
            PASSPHRASE.as_bytes(),
            SystemTime::now()
        )
        .is_err(),
        "setup runs once"
    );
}

#[test]
fn recover_checks_the_recovery_key_then_replaces_the_passphrase() {
    let world = World::new();
    std::fs::write(
        world.paths.attempts_file(),
        r#"{"failures": 7, "last_failure_ms": 1}"#,
    )
    .unwrap();
    let host = world.host();
    assert_eq!(
        console::recover(&world.paths, &host, "not the key", b"new").unwrap_err(),
        "wrong recovery key"
    );
    assert_eq!(
        host.calls_to("cryptsetup").len(),
        1,
        "nothing changes after a wrong key"
    );

    let host = FakeHost {
        keys: vec![b"ABCDEFGH".to_vec()],
        ..world.host()
    };
    console::recover(&world.paths, &host, "abcd-efgh", b"new passphrase").unwrap();
    let calls = host.calls_to("cryptsetup");
    let actions: Vec<&str> = calls.iter().map(|(args, _)| args[0].as_str()).collect();
    assert_eq!(actions, ["open", "luksKillSlot", "luksAddKey"]);
    assert!(calls[0].0.contains(&"--test-passphrase".to_string()));
    assert_eq!(calls[2].1.as_deref(), Some(&b"ABCDEFGHnew passphrase"[..]));
    assert_eq!(world.read_json(world.paths.attempts_file())["failures"], 0);
}

/// A process folder as a build leaves it: the binary and its manifest.
fn process_folder(world: &World, name: &str, binary: &str) -> PathBuf {
    let folder = world.root.join("build").join(name);
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("manifest.json"),
        format!(r#"{{"name": "{name}", "kind": "app", "command": ["./{name}"], "protocol": 1}}"#),
    )
    .unwrap();
    let program = folder.join(name);
    std::fs::write(&program, binary).unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
    folder
}

fn mounted_host(world: &World) -> FakeHost {
    let host = world.host();
    host.state.lock().unwrap().is_mounted = true;
    host
}

fn staged_entries(world: &World) -> Vec<std::ffi::OsString> {
    std::fs::read_dir(world.paths.processes_dir().join(".staging"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect()
}

#[test]
fn install_stages_chowns_and_renames_a_process_into_place() {
    let world = World::new();
    let host = mounted_host(&world);
    let folder = process_folder(&world, "app-notes", "first build");

    assert_eq!(
        install::install(&world.paths, &host, &folder).unwrap(),
        "app-notes"
    );

    let installed = world.paths.processes_dir().join("app-notes");
    assert_eq!(
        std::fs::read_to_string(installed.join("app-notes")).unwrap(),
        "first build"
    );
    let mode = std::fs::metadata(installed.join("app-notes"))
        .unwrap()
        .mode();
    assert_eq!(mode & 0o777, 0o755, "the binary stays executable");
    let staged = world.paths.processes_dir().join(".staging/app-notes");
    assert!(
        host.commands()
            .contains(&format!("chown -R 200000:200000 {}", staged.display())),
        "chowned while staged, before the runner can see it: {:#?}",
        host.commands()
    );
    assert!(staged_entries(&world).is_empty());
}

#[test]
fn install_replaces_an_installed_process_whole() {
    let world = World::new();
    let host = mounted_host(&world);
    let folder = process_folder(&world, "app-notes", "first build");
    install::install(&world.paths, &host, &folder).unwrap();
    let folder = process_folder(&world, "app-notes", "second build");

    install::install(&world.paths, &host, &folder).unwrap();

    let installed = world.paths.processes_dir().join("app-notes");
    assert_eq!(
        std::fs::read_to_string(installed.join("app-notes")).unwrap(),
        "second build"
    );
    assert!(staged_entries(&world).is_empty(), "the old copy is gone");
}

#[test]
fn install_refuses_while_locked_and_folders_that_are_not_processes() {
    let world = World::new();
    let folder = process_folder(&world, "app-notes", "build");
    assert!(
        install::install(&world.paths, &world.host(), &folder)
            .unwrap_err()
            .contains("locked")
    );

    let host = mounted_host(&world);
    let misnamed = process_folder(&world, "app-other", "build");
    std::fs::rename(&misnamed, world.root.join("build/app-renamed")).unwrap();
    assert!(
        install::install(&world.paths, &host, &world.root.join("build/app-renamed"))
            .unwrap_err()
            .contains("not the folder's name")
    );

    let linked = process_folder(&world, "app-linked", "build");
    std::os::unix::fs::symlink("/etc/shadow", linked.join("secrets")).unwrap();
    assert!(
        install::install(&world.paths, &host, &linked)
            .unwrap_err()
            .contains("neither a file nor a folder")
    );
    assert!(!world.paths.processes_dir().join("app-linked").exists());

    assert!(install::install(&world.paths, &host, Path::new("/")).is_err());
}
