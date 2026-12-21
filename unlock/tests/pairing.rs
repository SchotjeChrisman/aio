//! Who gets through which port (Rule 6, SPEC 3): paired devices on 7443, pairing on 7444
//! only while a code is valid, and the code's rules.

mod support;

use std::sync::Arc;
use std::time::{Duration, SystemTime};

use aio_unlock::console;
use aio_unlock::settings::Limits;
use aio_unlock::utc;
use serde_json::json;
use support::{Device, World, wait_until};

fn limits() -> Limits {
    Limits {
        tick: Duration::from_millis(50),
        ..Limits::default()
    }
}

async fn port_is_closed(world: &World) -> bool {
    tokio::net::TcpStream::connect(world.pair_address())
        .await
        .is_err()
}

#[tokio::test]
async fn only_active_devices_pass_the_handshake_on_7443() {
    let world = World::new();
    let (desktop, laptop, waiting, stranger) = (
        Device::new("desktop"),
        Device::new("laptop"),
        Device::new("waiting"),
        Device::new("stranger"),
    );
    world.write_devices(&[
        (&desktop, "active"),
        (&laptop, "active"),
        (&waiting, "waiting"),
    ]);
    let running = world.start(Arc::new(world.host()), limits()).await;

    assert_eq!(
        desktop
            .request(running.address, "GET", "/v1/state", None)
            .await
            .unwrap()
            .status,
        200
    );
    assert!(
        stranger
            .request(running.address, "GET", "/v1/state", None)
            .await
            .is_err(),
        "unpaired"
    );
    assert!(
        waiting
            .request(running.address, "GET", "/v1/state", None)
            .await
            .is_err(),
        "waiting"
    );

    let path = format!("/v1/devices/{}", laptop.fingerprint);
    assert_eq!(
        desktop
            .request(running.address, "DELETE", &path, None)
            .await
            .unwrap()
            .status,
        204
    );
    assert!(
        laptop
            .request(running.address, "GET", "/v1/state", None)
            .await
            .is_err(),
        "removed"
    );
    assert_eq!(
        desktop
            .request(running.address, "DELETE", &path, None)
            .await
            .unwrap()
            .status,
        404
    );
}

#[tokio::test]
async fn port_7444_is_closed_without_a_code_and_serves_only_pairing() {
    let world = World::new();
    let desktop = Device::new("desktop");
    world.write_devices(&[(&desktop, "active")]);
    let running = world.start(Arc::new(world.host()), limits()).await;
    assert!(port_is_closed(&world).await);

    let answer = desktop
        .request(running.address, "POST", "/v1/pair-code", None)
        .await
        .unwrap();
    assert_eq!(answer.status, 200);
    wait_until(|| running.pairing_address.borrow().is_some()).await;
    let phone = Device::new("phone");
    assert_eq!(
        phone
            .request(world.pair_address(), "GET", "/v1/state", None)
            .await
            .unwrap()
            .status,
        404
    );
    assert_eq!(
        desktop
            .request(
                running.address,
                "POST",
                "/v1/pair",
                Some(json!({"code": "x", "name": "x"}))
            )
            .await
            .unwrap()
            .status,
        404
    );
}

#[tokio::test]
async fn the_first_device_pairs_with_the_console_code_and_is_active_at_once() {
    let world = World::new();
    let running = world.start(Arc::new(world.host()), limits()).await;
    let now = SystemTime::now();
    let issued = console::issue_first_device_code(&world.paths, now).unwrap();
    assert_eq!(
        issued.expires_at,
        utc::rfc3339(now + Duration::from_secs(600)),
        "first-device codes last 10 minutes"
    );
    assert_eq!(issued.code.len(), 10);
    wait_until(|| running.pairing_address.borrow().is_some()).await;

    let desktop = Device::new("desktop");
    let body = json!({"code": issued.code.to_lowercase(), "name": "Desktop"});
    let answer = desktop
        .request(world.pair_address(), "POST", "/v1/pair", Some(body))
        .await
        .unwrap();
    assert_eq!(
        (answer.status, &answer.body),
        (
            200,
            &json!({"state": "active", "fingerprint": desktop.fingerprint})
        )
    );
    assert_eq!(
        desktop
            .request(running.address, "GET", "/v1/state", None)
            .await
            .unwrap()
            .status,
        200
    );
    wait_until(|| running.pairing_address.borrow().is_none()).await;
    assert!(port_is_closed(&world).await, "a used code closes 7444");
    assert_eq!(
        world.read_json(world.paths.devices_file())[0]["name"],
        "Desktop"
    );
}

#[tokio::test]
async fn a_later_device_waits_until_a_paired_device_confirms_it() {
    let world = World::new();
    let desktop = Device::new("desktop");
    world.write_devices(&[(&desktop, "active")]);
    let running = world.start(Arc::new(world.host()), limits()).await;
    let before = SystemTime::now();
    let issued = desktop
        .request(running.address, "POST", "/v1/pair-code", None)
        .await
        .unwrap()
        .body;
    let code = issued["code"].as_str().unwrap().to_string();
    let expires_at = issued["expires_at"].as_str().unwrap();
    let five_minutes = Duration::from_secs(300);
    assert!(
        [
            utc::rfc3339(before + five_minutes),
            utc::rfc3339(before + five_minutes + Duration::from_secs(1))
        ]
        .iter()
        .any(|t| t == expires_at),
        "later-device codes last 5 minutes, got {expires_at}"
    );
    wait_until(|| running.pairing_address.borrow().is_some()).await;

    // The paired device waits on the code while the new one pairs.
    let poll_path = format!("/v1/pair-code/{code}");
    let address = running.address;
    let waiting = tokio::spawn(async move {
        let started = std::time::Instant::now();
        (
            Device::request(&desktop, address, "GET", &poll_path, None)
                .await
                .unwrap(),
            started.elapsed(),
            desktop,
        )
    });
    tokio::time::sleep(Duration::from_millis(300)).await;
    let phone = Device::new("phone");
    let answer = phone
        .request(
            world.pair_address(),
            "POST",
            "/v1/pair",
            Some(json!({"code": code, "name": "Phone"})),
        )
        .await
        .unwrap();
    assert_eq!(answer.body["state"], "waiting");

    let (polled, waited, desktop) = waiting.await.unwrap();
    assert_eq!(
        polled.body,
        json!({"state": "paired", "device": {"name": "Phone", "fingerprint": phone.fingerprint}})
    );
    assert!(
        waited < Duration::from_secs(5),
        "the long poll answers when the device pairs, took {waited:?}"
    );
    assert!(
        phone
            .request(running.address, "GET", "/v1/state", None)
            .await
            .is_err(),
        "waiting fails 7443"
    );
    let devices = desktop
        .request(running.address, "GET", "/v1/devices", None)
        .await
        .unwrap()
        .body;
    assert_eq!(devices["devices"][1]["state"], "waiting");

    let confirm = format!("/v1/devices/{}/confirm", phone.fingerprint);
    assert_eq!(
        desktop
            .request(running.address, "POST", &confirm, None)
            .await
            .unwrap()
            .body,
        json!({"state": "active"})
    );
    assert_eq!(
        phone
            .request(running.address, "GET", "/v1/state", None)
            .await
            .unwrap()
            .status,
        200
    );
    let gone = desktop
        .request(
            running.address,
            "GET",
            &format!("/v1/pair-code/{code}"),
            None,
        )
        .await
        .unwrap();
    assert_eq!(gone.status, 404, "a confirmed code is no longer readable");
}

#[tokio::test]
async fn five_wrong_tries_kill_the_code_and_close_7444() {
    let world = World::new();
    let desktop = Device::new("desktop");
    world.write_devices(&[(&desktop, "active")]);
    let running = world.start(Arc::new(world.host()), limits()).await;
    let code = desktop
        .request(running.address, "POST", "/v1/pair-code", None)
        .await
        .unwrap()
        .body["code"]
        .clone();
    wait_until(|| running.pairing_address.borrow().is_some()).await;

    let guesser = Device::new("guesser");
    for _ in 0..5 {
        let answer = guesser
            .request(
                world.pair_address(),
                "POST",
                "/v1/pair",
                Some(json!({"code": "AAAAAAAAAA", "name": "g"})),
            )
            .await;
        assert_eq!(answer.unwrap().status, 403);
    }
    wait_until(|| running.pairing_address.borrow().is_none()).await;
    assert!(port_is_closed(&world).await);
    let status = desktop
        .request(
            running.address,
            "GET",
            &format!("/v1/pair-code/{}", code.as_str().unwrap()),
            None,
        )
        .await
        .unwrap();
    assert_eq!(status.body, json!({"state": "expired"}));
}

#[tokio::test]
async fn a_new_code_replaces_the_old_one() {
    let world = World::new();
    let desktop = Device::new("desktop");
    world.write_devices(&[(&desktop, "active")]);
    let running = world.start(Arc::new(world.host()), limits()).await;
    let old = desktop
        .request(running.address, "POST", "/v1/pair-code", None)
        .await
        .unwrap()
        .body["code"]
        .clone();
    let new = desktop
        .request(running.address, "POST", "/v1/pair-code", None)
        .await
        .unwrap()
        .body["code"]
        .clone();
    wait_until(|| running.pairing_address.borrow().is_some()).await;

    let old_status = desktop
        .request(
            running.address,
            "GET",
            &format!("/v1/pair-code/{}", old.as_str().unwrap()),
            None,
        )
        .await
        .unwrap();
    assert_eq!(old_status.status, 404);
    let phone = Device::new("phone");
    let with_old = phone
        .request(
            world.pair_address(),
            "POST",
            "/v1/pair",
            Some(json!({"code": old, "name": "Phone"})),
        )
        .await
        .unwrap();
    assert_eq!(with_old.status, 403);
    let with_new = phone
        .request(
            world.pair_address(),
            "POST",
            "/v1/pair",
            Some(json!({"code": new, "name": "Phone"})),
        )
        .await
        .unwrap();
    assert_eq!(with_new.status, 200);
}

#[tokio::test]
async fn an_unconfirmed_device_is_dropped_when_its_code_expires() {
    let world = World::new();
    let desktop = Device::new("desktop");
    world.write_devices(&[(&desktop, "active")]);
    let limits = Limits {
        later_device_code_lifetime: Duration::from_millis(800),
        ..limits()
    };
    let running = world.start(Arc::new(world.host()), limits).await;
    let code = desktop
        .request(running.address, "POST", "/v1/pair-code", None)
        .await
        .unwrap()
        .body["code"]
        .clone();
    wait_until(|| running.pairing_address.borrow().is_some()).await;
    let phone = Device::new("phone");
    phone
        .request(
            world.pair_address(),
            "POST",
            "/v1/pair",
            Some(json!({"code": code, "name": "Phone"})),
        )
        .await
        .unwrap();
    assert_eq!(
        world
            .read_json(world.paths.devices_file())
            .as_array()
            .unwrap()
            .len(),
        2
    );

    wait_until(|| {
        world
            .read_json(world.paths.devices_file())
            .as_array()
            .unwrap()
            .len()
            == 1
    })
    .await;
    let status = desktop
        .request(
            running.address,
            "GET",
            &format!("/v1/pair-code/{}", code.as_str().unwrap()),
            None,
        )
        .await
        .unwrap();
    assert_eq!(status.body, json!({"state": "expired"}));
    let confirm = format!("/v1/devices/{}/confirm", phone.fingerprint);
    assert_eq!(
        desktop
            .request(running.address, "POST", &confirm, None)
            .await
            .unwrap()
            .status,
        404
    );
}

#[tokio::test]
async fn pairing_refuses_bad_names_known_devices_and_dead_codes() {
    let world = World::new();
    let desktop = Device::new("desktop");
    world.write_devices(&[(&desktop, "active")]);
    let running = world.start(Arc::new(world.host()), limits()).await;
    let code = desktop
        .request(running.address, "POST", "/v1/pair-code", None)
        .await
        .unwrap()
        .body["code"]
        .clone();
    wait_until(|| running.pairing_address.borrow().is_some()).await;

    assert_eq!(pair(&world, &Device::new("phone"), &code, "").await, 400);
    assert_eq!(
        pair(&world, &desktop, &code, "Desktop again").await,
        409,
        "an already paired certificate"
    );
    assert_eq!(
        pair(&world, &Device::new("phone"), &code, "Phone").await,
        200,
        "neither refusal used up the code"
    );
}

async fn pair(world: &World, device: &Device, code: &serde_json::Value, name: &str) -> u16 {
    let body = json!({"code": code, "name": name});
    device
        .request(world.pair_address(), "POST", "/v1/pair", Some(body))
        .await
        .unwrap()
        .status
}

#[tokio::test]
async fn a_device_left_waiting_by_a_restart_is_dropped() {
    let world = World::new();
    let (desktop, phone) = (Device::new("desktop"), Device::new("phone"));
    world.write_devices(&[(&desktop, "active"), (&phone, "waiting")]);
    let running = world.start(Arc::new(world.host()), limits()).await;
    let confirm = format!("/v1/devices/{}/confirm", phone.fingerprint);
    assert_eq!(
        desktop
            .request(running.address, "POST", &confirm, None)
            .await
            .unwrap()
            .status,
        404
    );
    assert_eq!(
        world
            .read_json(world.paths.devices_file())
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[tokio::test]
async fn a_console_code_replaces_the_waiting_device_before_the_next_tick() {
    let world = World::new();
    let desktop = Device::new("desktop");
    world.write_devices(&[(&desktop, "active")]);
    let slow_tick = Limits {
        tick: Duration::from_secs(3600),
        ..Limits::default()
    };
    let running = world.start(Arc::new(world.host()), slow_tick).await;
    let code = desktop
        .request(running.address, "POST", "/v1/pair-code", None)
        .await
        .unwrap()
        .body["code"]
        .clone();
    wait_until(|| running.pairing_address.borrow().is_some()).await;
    let phone = Device::new("phone");
    let paired = phone
        .request(
            world.pair_address(),
            "POST",
            "/v1/pair",
            Some(json!({"code": code, "name": "Phone"})),
        )
        .await
        .unwrap();
    assert_eq!(paired.body["state"], "waiting");

    console::issue_first_device_code(&world.paths, SystemTime::now()).unwrap();
    let confirm = desktop
        .request(
            running.address,
            "POST",
            &format!("/v1/devices/{}/confirm", phone.fingerprint),
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        confirm.status, 404,
        "the console code replaced the phone's code"
    );
}
