//! Unlocking (SPEC 2) against a stand-in host: the order of the steps, what the runner is
//! handed, the waits and refusals, and what a restart finds.

mod support;

use std::os::unix::fs::PermissionsExt;
use std::sync::Arc;
use std::time::Duration;

use aio_unlock::LockState;
use aio_unlock::settings::Limits;
use serde_json::json;
use support::{Device, FakeHost, PASSPHRASE, UNITS, World, wait_until};

async fn unlock(
    device: &Device,
    address: std::net::SocketAddr,
    passphrase: &str,
) -> support::Answer {
    device
        .request(
            address,
            "POST",
            "/v1/unlock",
            Some(json!({"passphrase": passphrase})),
        )
        .await
        .unwrap()
}

fn paired_world() -> (World, Device) {
    let world = World::new();
    let desktop = Device::new("desktop");
    world.write_devices(&[(&desktop, "active")]);
    (world, desktop)
}

#[tokio::test]
async fn unlock_opens_mounts_hands_over_and_starts_the_units_in_order() {
    let (world, desktop) = paired_world();
    std::fs::create_dir_all(world.paths.run_dir()).unwrap();
    std::fs::write(world.paths.ready_file(), "from the last run").unwrap();
    let host = Arc::new(world.host());
    let running = world.start(host.clone(), Limits::default()).await;

    let wrong = unlock(&desktop, running.address, "wrong").await;
    assert_eq!(
        (wrong.status, wrong.header("retry-after")),
        (403, Some("1"))
    );
    let state = desktop
        .request(running.address, "GET", "/v1/state", None)
        .await
        .unwrap()
        .body;
    assert_eq!(state["state"], "locked");
    assert_eq!(state["failed_attempts"][0]["device"], "desktop");
    tokio::time::sleep(Duration::from_millis(1100)).await;

    let answer = unlock(&desktop, running.address, PASSPHRASE).await;
    assert_eq!(
        (answer.status, &answer.body),
        (200, &json!({"state": "unlocked"}))
    );

    let opens = host
        .calls_to("cryptsetup")
        .into_iter()
        .filter(|(args, _)| args[0] == "open")
        .collect::<Vec<_>>();
    let (args, stdin) = opens.last().unwrap();
    assert_eq!(
        stdin.as_deref(),
        Some(PASSPHRASE.as_bytes()),
        "on stdin, no trailing newline"
    );
    assert!(
        !args.iter().any(|arg| arg.contains(PASSPHRASE)),
        "never in argv"
    );
    let starts: Vec<String> = host
        .calls_to("systemctl")
        .into_iter()
        .map(|(args, _)| args.join(" "))
        .collect();
    assert_eq!(starts, UNITS.map(|unit| format!("start {unit}")));
    assert_eq!(
        host.state.lock().unwrap().ready_existed_at_start,
        Some(false),
        "a stale run/ready is removed first"
    );

    let copy = world.paths.runner_server_key_file();
    assert_eq!(
        std::fs::read(&copy).unwrap(),
        std::fs::read(world.paths.server_key_file()).unwrap()
    );
    assert_eq!(
        std::fs::metadata(&copy).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert!(
        host.commands()
            .contains(&format!("chown 200000:200000 {}", copy.display()))
    );

    assert_eq!(
        world.read_json(world.paths.moved_failed_file())[0]["device"],
        "desktop"
    );
    assert_eq!(world.read_json(world.paths.failed_file()), json!([]));
    assert_eq!(world.read_json(world.paths.attempts_file())["failures"], 0);
    let state = desktop
        .request(running.address, "GET", "/v1/state", None)
        .await
        .unwrap()
        .body;
    assert_eq!(state, json!({"state": "unlocked", "failed_attempts": []}));
    assert_eq!(
        unlock(&desktop, running.address, PASSPHRASE).await.status,
        409,
        "already unlocked"
    );
}

#[tokio::test]
async fn a_second_unlock_while_unlocking_gets_409() {
    let world = World::new();
    let (desktop, laptop) = (Device::new("desktop"), Device::new("laptop"));
    world.write_devices(&[(&desktop, "active"), (&laptop, "active")]);
    let host = Arc::new(FakeHost {
        open_delay: Duration::from_millis(800),
        ..world.host()
    });
    let running = world.start(host, Limits::default()).await;
    let address = running.address;
    let first = tokio::spawn(async move { unlock(&desktop, address, PASSPHRASE).await });
    wait_until(|| running.service.lock_state() == LockState::Unlocking).await;

    assert_eq!(
        unlock(&laptop, running.address, PASSPHRASE).await.status,
        409
    );
    assert_eq!(first.await.unwrap().status, 200);
}

#[tokio::test]
async fn a_try_during_the_wait_gets_429_and_the_wait_survives_a_restart() {
    let (world, desktop) = paired_world();
    let host = Arc::new(world.host());
    let running = world.start(host.clone(), Limits::default()).await;
    assert_eq!(unlock(&desktop, running.address, "wrong").await.status, 403);
    let too_soon = unlock(&desktop, running.address, PASSPHRASE).await;
    assert_eq!(
        (too_soon.status, too_soon.header("retry-after")),
        (429, Some("1"))
    );
    tokio::time::sleep(Duration::from_millis(1100)).await;
    let second = unlock(&desktop, running.address, "wrong again").await;
    assert_eq!(
        (second.status, second.header("retry-after")),
        (403, Some("2")),
        "the wait doubles"
    );
    drop(running);

    let restarted = world.start(Arc::new(world.host()), Limits::default()).await;
    let after_restart = unlock(&desktop, restarted.address, PASSPHRASE).await;
    assert_eq!(after_restart.status, 429);
    assert!(matches!(
        after_restart.header("retry-after"),
        Some("1" | "2")
    ));
}

#[tokio::test]
async fn a_body_that_is_not_an_object_is_refused_without_counting_a_failure() {
    let (world, desktop) = paired_world();
    let running = world.start(Arc::new(world.host()), Limits::default()).await;
    let answer = desktop
        .request(
            running.address,
            "POST",
            "/v1/unlock",
            Some(json!(["wrong"])),
        )
        .await
        .unwrap();
    assert_eq!(answer.status, 400);
    let state = desktop
        .request(running.address, "GET", "/v1/state", None)
        .await
        .unwrap()
        .body;
    assert_eq!(state["failed_attempts"], json!([]));
}

#[tokio::test]
async fn a_runner_that_never_gets_ready_still_unlocks_with_a_warning() {
    let (world, desktop) = paired_world();
    let host = Arc::new(FakeHost {
        writes_ready: false,
        ..world.host()
    });
    let running = world
        .start(
            host,
            Limits {
                ready_wait: Duration::from_millis(300),
                ..Limits::default()
            },
        )
        .await;
    let answer = unlock(&desktop, running.address, PASSPHRASE).await;
    assert_eq!(
        answer.body,
        json!({"state": "unlocked", "warning": "runner not ready"})
    );
}

#[tokio::test]
async fn a_failure_after_the_open_closes_the_volume_again() {
    let (world, desktop) = paired_world();
    let host = Arc::new(FakeHost {
        failing_unit: Some(UNITS[1].into()),
        ..world.host()
    });
    let running = world.start(host.clone(), Limits::default()).await;
    assert_eq!(
        unlock(&desktop, running.address, PASSPHRASE).await.status,
        500
    );
    let state = host.state.lock().unwrap();
    assert!(!state.is_open && !state.is_mounted);
    drop(state);
    let stops: Vec<String> = host
        .calls_to("systemctl")
        .into_iter()
        .filter(|(args, _)| args[0] == "stop")
        .map(|(args, _)| args[1].clone())
        .collect();
    assert_eq!(
        stops,
        UNITS
            .iter()
            .rev()
            .map(|unit| unit.to_string())
            .collect::<Vec<_>>()
    );
    assert_eq!(running.service.lock_state(), LockState::Locked);
}

#[tokio::test]
async fn a_restart_while_unlocked_starts_the_units_again_without_the_passphrase() {
    let (world, desktop) = paired_world();
    std::fs::create_dir_all(world.paths.run_dir()).unwrap();
    std::fs::write(world.paths.ready_file(), "").unwrap();
    let host = Arc::new(world.host());
    {
        let mut state = host.state.lock().unwrap();
        state.is_open = true;
        state.is_mounted = true;
    }
    let running = world.start(host.clone(), Limits::default()).await;
    assert_eq!(running.service.lock_state(), LockState::Unlocked);
    let starts: Vec<String> = host
        .calls_to("systemctl")
        .into_iter()
        .map(|(args, _)| args.join(" "))
        .collect();
    assert_eq!(starts, UNITS.map(|unit| format!("start {unit}")));
    assert!(
        !host
            .commands()
            .iter()
            .any(|command| command.starts_with("cryptsetup open"))
    );
    assert!(
        world.paths.ready_file().exists(),
        "a running runner's ready file stays"
    );
    let state = desktop
        .request(running.address, "GET", "/v1/state", None)
        .await
        .unwrap()
        .body;
    assert_eq!(state["state"], "unlocked");
}

#[tokio::test]
async fn a_volume_open_but_not_mounted_is_closed_on_start() {
    let (world, _) = paired_world();
    let host = Arc::new(world.host());
    host.state.lock().unwrap().is_open = true;
    let running = world.start(host.clone(), Limits::default()).await;
    assert_eq!(running.service.lock_state(), LockState::Locked);
    assert!(!host.state.lock().unwrap().is_open);
}

#[tokio::test]
async fn low_free_space_shows_as_a_warning() {
    let (world, desktop) = paired_world();
    let host = Arc::new(FakeHost {
        free_bytes: 5_000_000_000,
        ..world.host()
    });
    let running = world.start(host, Limits::default()).await;
    let state = desktop
        .request(running.address, "GET", "/v1/state", None)
        .await
        .unwrap()
        .body;
    assert!(
        state["warning"].as_str().unwrap().contains("5.0 GB free"),
        "{state}"
    );
}
