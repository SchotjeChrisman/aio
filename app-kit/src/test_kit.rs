//! Runs an app in-process against a fake runner, a temporary SQLite file and scripted
//! connectors (SPEC 5.6). Screen documents come back typed, for insta snapshots.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use aio_protocol::envelope::{Envelope, EnvelopeError, EnvelopeKind, ErrorCode, RUNNER};
use aio_protocol::process::{ActionOutcome, ActionRequest, Register, ScreenRef, ScreenUpdate};
use aio_protocol::screen::ScreenDocument;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;

use crate::context::{new_id, parse_body};
use crate::messages::{ACTION, REGISTER, SCREEN_CLOSE, SCREEN_OPEN, SCREEN_UPDATE};
use crate::runtime::{serve, write_lines};
use crate::{App, Error, TempDataDir};

/// A connector's answers: given a request's type and body, its answer.
pub type Script = Box<dyn FnMut(&str, Value) -> Result<Value, EnvelopeError> + Send>;

#[derive(Clone, Debug, PartialEq)]
pub struct ConnectorCall {
    pub connector: String,
    pub message: String,
    pub body: Value,
}

/// An answer, with the screen updates the app sent before it.
#[derive(Debug)]
pub struct Answered<T> {
    pub updates: Vec<ScreenUpdate>,
    pub answer: T,
}

/// An unknown request, which the app answers at once and only after every line sent
/// before it, so its answer marks that the app has seen all of them.
const BARRIER: &str = "test.barrier";
const DUPLEX_BUFFER: usize = 1 << 20;
const PATIENCE: Duration = Duration::from_secs(10);

type Connectors = Arc<Mutex<HashMap<String, Script>>>;
type Calls = Arc<Mutex<Vec<ConnectorCall>>>;

pub struct TestKit {
    app_name: String,
    registration: Register,
    to_app: mpsc::UnboundedSender<Envelope>,
    from_app: mpsc::UnboundedReceiver<Envelope>,
    connectors: Connectors,
    calls: Calls,
    busy: watch::Receiver<usize>,
    tasks: Vec<JoinHandle<()>>,
    data: TempDataDir,
}

impl TestKit {
    /// Starts the app on `data` and answers its registration. An app that stops before
    /// registering (a refused migration) gives its error.
    pub async fn start(app: App, data: TempDataDir, connectors: Vec<(&str, Script)>) -> Result<TestKit, Error> {
        let app_name = app.name.clone();
        let (app_end, runner_end) = tokio::io::duplex(DUPLEX_BUFFER);
        let (busy, busy_seen) = watch::channel(0);
        let app_task = tokio::spawn(serve(app, app_end, data.path().to_path_buf(), busy));

        let connectors: Connectors = Arc::new(Mutex::new(
            connectors.into_iter().map(|(name, script)| (name.to_string(), script)).collect(),
        ));
        let calls: Calls = Arc::default();
        let (reading, writing) = tokio::io::split(runner_end);
        let (to_app, queue) = mpsc::unbounded_channel();
        let (forward, mut from_app) = mpsc::unbounded_channel();
        let writer = tokio::spawn(async move {
            write_lines(writing, queue).await.expect("the fake runner writes to the app");
        });
        let fake_runner = tokio::spawn(run_fake_runner(
            reading,
            app_name.clone(),
            to_app.clone(),
            forward,
            connectors.clone(),
            calls.clone(),
        ));

        let Some(register) = from_app.recv().await else {
            let stopped = app_task.await.expect("the app panicked");
            return Err(stopped.err().unwrap_or_else(|| Error::Invalid("the app stopped before registering".into())));
        };
        assert_eq!(register.message, REGISTER, "the app's first request");
        let registration: Register = parse_body(&register)?;
        to_app.send(Envelope::response(new_id(), &register, Ok(json!({})))).expect("the app is running");

        let app_task = tokio::spawn(async move {
            if let Ok(Err(error)) = app_task.await {
                panic!("the app stopped: {error}");
            }
        });
        Ok(TestKit {
            app_name,
            registration,
            to_app,
            from_app,
            connectors,
            calls,
            busy: busy_seen,
            tasks: vec![app_task, writer, fake_runner],
            data,
        })
    }

    /// The app's folder, for looking at its copy.
    pub fn data_dir(&self) -> &std::path::Path {
        self.data.path()
    }

    pub fn registration(&self) -> &Register {
        &self.registration
    }

    pub async fn open(&mut self, screen: &str) -> Answered<Result<ScreenDocument, EnvelopeError>> {
        let body = json!(ScreenRef { screen: screen.to_string() });
        let (updates, response) = self.request(SCREEN_OPEN, body).await;
        let answer = response_body(response).map(|body| serde_json::from_value(body).expect("a screen document"));
        Answered { updates, answer }
    }

    pub async fn close(&mut self, screen: &str) {
        let body = json!(ScreenRef { screen: screen.to_string() });
        self.send(Envelope::event(new_id(), &self.app_name, SCREEN_CLOSE, body));
        self.settle().await;
    }

    pub async fn action(&mut self, action: ActionRequest) -> Answered<Result<ActionOutcome, EnvelopeError>> {
        let (updates, response) = self.request(ACTION, json!(action)).await;
        let answer = response_body(response).map(|body| serde_json::from_value(body).expect("an action outcome"));
        Answered { updates, answer }
    }

    /// Sends an event as `from` would, and returns the updates sent until the app is idle.
    pub async fn event(&mut self, from: &str, message: &str, body: Value) -> Vec<ScreenUpdate> {
        let mut event = Envelope::event(new_id(), &self.app_name, message, body);
        event.from = from.to_string();
        self.send(event);
        self.settle().await
    }

    /// Waits until the app has handled everything sent so far and its background work has
    /// ended, and returns the screen updates sent meanwhile.
    pub async fn settle(&mut self) -> Vec<ScreenUpdate> {
        let (mut updates, _) = self.request(BARRIER, Value::Null).await;
        tokio::time::timeout(PATIENCE, self.busy.wait_for(|busy| *busy == 0))
            .await
            .expect("the app's background work ended in time")
            .expect("the app is running");
        let (later, _) = self.request(BARRIER, Value::Null).await;
        updates.extend(later);
        updates
    }

    /// Replaces a connector's answers from now on.
    pub fn script(&self, connector: &str, script: Script) {
        self.connectors.lock().unwrap().insert(connector.to_string(), script);
    }

    /// The connector calls made since the last time this was asked.
    pub fn take_calls(&self) -> Vec<ConnectorCall> {
        std::mem::take(&mut *self.calls.lock().unwrap())
    }

    fn send(&self, envelope: Envelope) {
        self.to_app.send(envelope).expect("the app is running");
    }

    /// Sends a request from the runner and waits for its answer, keeping the screen
    /// updates that came before it.
    async fn request(&mut self, message: &str, body: Value) -> (Vec<ScreenUpdate>, Envelope) {
        let mut request = Envelope::request(new_id(), &self.app_name, message, body);
        request.from = RUNNER.to_string();
        let id = request.id.clone();
        self.send(request);
        let mut updates = Vec::new();
        loop {
            let received = tokio::time::timeout(PATIENCE, self.from_app.recv())
                .await
                .unwrap_or_else(|_| panic!("no answer to {message}"))
                .expect("the app is running");
            if received.kind == EnvelopeKind::Response && received.reply_to.as_deref() == Some(id.as_str()) {
                return (updates, received);
            }
            assert_eq!(received.message, SCREEN_UPDATE, "the app sent the runner something unexpected");
            updates.push(parse_body(&received).expect("a screen update"));
        }
    }
}

impl Drop for TestKit {
    fn drop(&mut self) {
        for task in &self.tasks {
            task.abort();
        }
    }
}

fn response_body(response: Envelope) -> Result<Value, EnvelopeError> {
    match response.error {
        Some(error) => Err(error),
        None => Ok(response.body.unwrap_or(Value::Null)),
    }
}

/// Answers requests to connectors from their scripts and passes everything else on.
async fn run_fake_runner<R: AsyncRead + Unpin>(
    reading: R,
    app_name: String,
    to_app: mpsc::UnboundedSender<Envelope>,
    forward: mpsc::UnboundedSender<Envelope>,
    connectors: Connectors,
    calls: Calls,
) {
    let mut lines = BufReader::new(reading).lines();
    while let Ok(Some(line)) = lines.next_line().await {
        let mut envelope: Envelope = serde_json::from_str(&line).expect("the app writes envelopes");
        envelope.from = app_name.clone();
        if envelope.kind != EnvelopeKind::Request || envelope.to == RUNNER {
            if forward.send(envelope).is_err() {
                return;
            }
            continue;
        }
        let answer = answer_from_script(&envelope, &connectors, &calls);
        let mut response = Envelope::response(new_id(), &envelope, answer);
        response.from = envelope.to.clone();
        if to_app.send(response).is_err() {
            return;
        }
    }
}

fn answer_from_script(request: &Envelope, connectors: &Connectors, calls: &Calls) -> Result<Value, EnvelopeError> {
    let body = request.body.clone().unwrap_or(Value::Null);
    calls.lock().unwrap().push(ConnectorCall {
        connector: request.to.clone(),
        message: request.message.clone(),
        body: body.clone(),
    });
    let mut connectors = connectors.lock().unwrap();
    let Some(script) = connectors.get_mut(&request.to) else {
        return Err(EnvelopeError::new(ErrorCode::Unavailable, format!("no scripted connector {}", request.to)));
    };
    script(&request.message, body)
}
