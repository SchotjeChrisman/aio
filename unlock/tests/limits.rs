//! The connection limits on both ports (SPEC 2): headers in time, small bodies, no idling,
//! at most a few connections at once.

mod support;

use std::sync::Arc;
use std::time::{Duration, Instant};

use aio_unlock::settings::Limits;
use serde_json::json;
use support::{Device, World, read_answer};
use tokio::io::AsyncWriteExt;

async fn started(limits: Limits) -> (World, Device, aio_unlock::Running) {
    let world = World::new();
    let desktop = Device::new("desktop");
    world.write_devices(&[(&desktop, "active")]);
    let running = world.start(Arc::new(world.host()), limits).await;
    (world, desktop, running)
}

#[tokio::test]
async fn a_connection_without_headers_in_time_is_closed() {
    let limits = Limits {
        header_timeout: Duration::from_millis(400),
        ..Limits::default()
    };
    let (_world, desktop, running) = started(limits).await;
    let mut tls = desktop.connect(running.address).await.unwrap();
    tls.write_all(b"GET /v1/state HTTP/1.1\r\n").await.unwrap();
    let started = Instant::now();
    let answer = read_answer(&mut tls).await;
    assert!(
        started.elapsed() < Duration::from_secs(3),
        "closed after {:?}",
        started.elapsed()
    );
    assert!(answer.map(|answer| answer.status == 408).unwrap_or(true));
}

#[tokio::test]
async fn bodies_over_four_kib_are_refused() {
    let (_world, desktop, running) = started(Limits::default()).await;
    let passphrase = "x".repeat(4096);
    let answer = desktop
        .request(
            running.address,
            "POST",
            "/v1/unlock",
            Some(json!({"passphrase": passphrase})),
        )
        .await
        .unwrap();
    assert_eq!(answer.status, 413);

    let chunk = "x".repeat(5000);
    let chunked = format!(
        "POST /v1/unlock HTTP/1.1\r\nhost: aio\r\ntransfer-encoding: chunked\r\n\r\n{:x}\r\n{chunk}\r\n0\r\n\r\n",
        chunk.len()
    );
    assert_eq!(
        desktop
            .send_raw(running.address, chunked.as_bytes())
            .await
            .unwrap()
            .status,
        413,
        "without a length"
    );
}

#[tokio::test]
async fn a_body_that_stops_coming_is_closed_after_the_idle_timeout() {
    let limits = Limits {
        idle_timeout: Duration::from_millis(400),
        ..Limits::default()
    };
    let (_world, desktop, running) = started(limits).await;
    let mut tls = desktop.connect(running.address).await.unwrap();
    tls.write_all(b"POST /v1/unlock HTTP/1.1\r\nhost: aio\r\ncontent-length: 40\r\n\r\n{\"pass")
        .await
        .unwrap();
    let started = Instant::now();
    let answer = read_answer(&mut tls).await.unwrap();
    assert_eq!(answer.status, 408);
    assert!(started.elapsed() < Duration::from_secs(3));
}

#[tokio::test]
async fn at_most_eight_connections_at_a_time() {
    let (_world, desktop, running) = started(Limits::default()).await;
    let mut open = Vec::new();
    for _ in 0..8 {
        open.push(desktop.connect(running.address).await.unwrap());
    }
    let ninth = desktop
        .request(running.address, "GET", "/v1/state", None)
        .await;
    assert!(ninth.is_err(), "the ninth connection is closed: {ninth:?}");

    open.pop();
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(
        desktop
            .request(running.address, "GET", "/v1/state", None)
            .await
            .unwrap()
            .status,
        200
    );
}
