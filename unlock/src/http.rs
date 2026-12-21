//! The HTTPS API on both ports (SPEC 2, 3): one request per connection, headers within the
//! header timeout, bodies of at most `max_body_bytes` read within the idle timeout.
//!
//! Port 7443, active devices only:
//!   GET    /v1/state                      -> StateAnswer
//!   POST   /v1/unlock {"passphrase"}      -> UnlockAnswer; 403 wrong, 409 busy or unlocked, 429 wait
//!   GET    /v1/devices                    -> DevicesAnswer
//!   POST   /v1/pair-code                  -> PairCodeAnswer
//!   GET    /v1/pair-code/<code>           -> PairCodeStatusAnswer, held while open; 404 unknown
//!   POST   /v1/devices/<fingerprint>/confirm -> ConfirmAnswer; 404 unknown
//!   DELETE /v1/devices/<fingerprint>      -> 204; 404 unknown
//! Port 7444, any device, only while a code is valid:
//!   POST   /v1/pair {"code", "name"}      -> PairAnswer; 403 wrong code, 409 known device, 410 no code

use std::convert::Infallible;
use std::pin::Pin;
use std::sync::Arc;
use std::time::SystemTime;

use hyper::body::{Body, Incoming};
use hyper::header::{CONTENT_LENGTH, CONTENT_TYPE, RETRY_AFTER};
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Method, Request, Response, StatusCode};
use hyper_util::rt::{TokioIo, TokioTimer};
use serde::Serialize;
use serde::de::DeserializeOwned;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::time::{Instant, timeout, timeout_at};

use crate::api::{
    ApiError, DevicesAnswer, PairCodeState, PairCodeStatusAnswer, PairRequest, UnlockRequest,
};
use crate::attempts::whole_seconds_up;
use crate::service::Service;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Door {
    /// Port 7443.
    PairedDevices,
    /// Port 7444.
    Pairing,
}

type Answer = Result<Response<String>, ApiError>;

/// Serves one request from the device with certificate `fingerprint`, then closes.
pub async fn serve_connection<S>(stream: S, door: Door, fingerprint: String, service: Arc<Service>)
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let header_timeout = service.limits.header_timeout;
    let handler = service_fn(move |request| {
        let (service, fingerprint) = (service.clone(), fingerprint.clone());
        async move {
            Ok::<_, Infallible>(
                handle(request, door, fingerprint, service)
                    .await
                    .unwrap_or_else(error_response),
            )
        }
    });
    // No keep-alive: a connection never idles between requests, and every request comes
    // through a fresh handshake that checks the device list again.
    let served = http1::Builder::new()
        .keep_alive(false)
        .timer(TokioTimer::new())
        .header_read_timeout(header_timeout)
        .serve_connection(TokioIo::new(stream), handler)
        .await;
    if let Err(error) = served {
        // Slow headers and vanished clients end here; neither needs more than a line.
        eprintln!("aio-unlock: connection ended: {error}");
    }
}

async fn handle(
    request: Request<Incoming>,
    door: Door,
    fingerprint: String,
    service: Arc<Service>,
) -> Answer {
    let segments: Vec<String> = request
        .uri()
        .path()
        .trim_matches('/')
        .split('/')
        .map(str::to_string)
        .collect();
    let segments: Vec<&str> = segments.iter().map(String::as_str).collect();
    let method = request.method().clone();
    match (door, &method, segments.as_slice()) {
        (Door::PairedDevices, &Method::GET, ["v1", "state"]) => json(
            StatusCode::OK,
            &blocking(move || service.state_answer()).await?,
        ),
        (Door::PairedDevices, &Method::POST, ["v1", "unlock"]) => {
            let unlock: UnlockRequest = read_json(request, &service).await?;
            if unlock.passphrase.is_empty() {
                return Err(ApiError::bad_request("the passphrase is empty"));
            }
            json(
                StatusCode::OK,
                &blocking(move || service.unlock(&fingerprint, unlock.passphrase.as_bytes()))
                    .await?,
            )
        }
        (Door::PairedDevices, &Method::GET, ["v1", "devices"]) => json(
            StatusCode::OK,
            &DevicesAnswer {
                devices: service.devices(),
            },
        ),
        (Door::PairedDevices, &Method::POST, ["v1", "pair-code"]) => json(
            StatusCode::OK,
            &service.new_later_device_code(SystemTime::now())?,
        ),
        (Door::PairedDevices, &Method::GET, ["v1", "pair-code", code]) => {
            json(StatusCode::OK, &wait_for_code_change(&service, code).await?)
        }
        (Door::PairedDevices, &Method::POST, ["v1", "devices", device, "confirm"]) => json(
            StatusCode::OK,
            &service.confirm(&device.to_lowercase(), SystemTime::now())?,
        ),
        (Door::PairedDevices, &Method::DELETE, ["v1", "devices", device]) => {
            service.remove(&device.to_lowercase())?;
            Ok(Response::builder()
                .status(StatusCode::NO_CONTENT)
                .body(String::new())
                .expect("a valid response"))
        }
        (Door::Pairing, &Method::POST, ["v1", "pair"]) => {
            let pair: PairRequest = read_json(request, &service).await?;
            json(
                StatusCode::OK,
                &service.pair(&fingerprint, pair, SystemTime::now())?,
            )
        }
        _ => Err(ApiError::not_found("no such endpoint")),
    }
}

/// The paired device waiting for the new one: answers at once unless the code is still
/// open, else when it changes or after `limits.long_poll`.
async fn wait_for_code_change(
    service: &Service,
    code: &str,
) -> Result<PairCodeStatusAnswer, ApiError> {
    let mut changes = service.watch_pairing_changes();
    let deadline = Instant::now() + service.limits.long_poll;
    loop {
        changes.borrow_and_update();
        let status = service
            .code_status(code, SystemTime::now())
            .ok_or_else(|| ApiError::not_found("no such pairing code"))?;
        if status.state != PairCodeState::Open
            || timeout_at(deadline, changes.changed()).await.is_err()
        {
            return Ok(status);
        }
    }
}

async fn read_json<T: DeserializeOwned>(
    request: Request<Incoming>,
    service: &Service,
) -> Result<T, ApiError> {
    let limit = service.limits.max_body_bytes;
    let declared_length = request
        .headers()
        .get(CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok()?.parse::<usize>().ok());
    if declared_length.is_some_and(|length| length > limit) {
        return Err(too_large(limit));
    }
    let body = timeout(
        service.limits.idle_timeout,
        read_body(request.into_body(), limit),
    )
    .await
    .map_err(|_| ApiError::new(408, "the body did not arrive in time"))??;
    let value: serde_json::Value = serde_json::from_slice(&body).map_err(not_expected_json)?;
    // serde also fills a struct from a JSON array by position, so `["x"]` would pass as a
    // passphrase; every body of this API is an object.
    if !value.is_object() {
        return Err(ApiError::bad_request("the body must be a JSON object"));
    }
    serde_json::from_value(value).map_err(not_expected_json)
}

/// serde's message can quote the value, which may be a passphrase: only kind and place.
fn not_expected_json(error: serde_json::Error) -> ApiError {
    ApiError::bad_request(format!(
        "the body is not the expected JSON ({:?} error at column {})",
        error.classify(),
        error.column()
    ))
}

async fn read_body(mut body: Incoming, limit: usize) -> Result<Vec<u8>, ApiError> {
    let mut bytes = Vec::new();
    while let Some(frame) =
        std::future::poll_fn(|context| Pin::new(&mut body).poll_frame(context)).await
    {
        let frame = frame
            .map_err(|error| ApiError::bad_request(format!("cannot read the body: {error}")))?;
        let Ok(data) = frame.into_data() else {
            continue;
        };
        if bytes.len() + data.len() > limit {
            return Err(too_large(limit));
        }
        bytes.extend_from_slice(&data);
    }
    Ok(bytes)
}

fn too_large(limit: usize) -> ApiError {
    ApiError::new(413, format!("bodies are at most {limit} bytes"))
}

/// Runs a step that waits on host commands off the async threads. The step finishes even
/// if the client goes away, so an unlock is never left half done.
async fn blocking<T: Send + 'static>(
    step: impl FnOnce() -> Result<T, ApiError> + Send + 'static,
) -> Result<T, ApiError> {
    tokio::task::spawn_blocking(step)
        .await
        .map_err(|error| ApiError::internal(format!("the step failed: {error}")))?
}

fn json(status: StatusCode, body: &impl Serialize) -> Answer {
    let body =
        serde_json::to_string(body).map_err(|error| ApiError::internal(error.to_string()))?;
    Ok(Response::builder()
        .status(status)
        .header(CONTENT_TYPE, "application/json")
        .body(body)
        .expect("a valid response"))
}

fn error_response(error: ApiError) -> Response<String> {
    let status = StatusCode::from_u16(error.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    let mut response = Response::builder()
        .status(status)
        .header(CONTENT_TYPE, "application/json");
    if let Some(wait) = error.retry_after {
        response = response.header(RETRY_AFTER, whole_seconds_up(wait));
    }
    response
        .body(serde_json::json!({ "error": error.message }).to_string())
        .expect("a valid response")
}
