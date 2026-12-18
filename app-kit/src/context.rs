//! What a handler, an event or a background task works through: calls to connectors and
//! the runner, the app's copy, and the open screens that follow each write.

use std::collections::{BTreeSet, HashMap};
use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use aio_protocol::envelope::{Envelope, EnvelopeError, ErrorCode, RUNNER};
use aio_protocol::process::{ScreenRef, ScreenUpdate};
use aio_protocol::screen::ScreenDocument;
use rusqlite::{Connection, Transaction, TransactionBehavior};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use tokio::sync::{OwnedMutexGuard, mpsc, oneshot, watch};

use crate::app::App;
use crate::database::open_reader;
use crate::messages::SCREEN_UPDATE;
use crate::{Error, log};

type Answer = Result<Value, EnvelopeError>;

#[derive(Clone)]
pub struct Context(Arc<Shared>);

struct Shared {
    app: App,
    outgoing: mpsc::UnboundedSender<Envelope>,
    pending: Mutex<HashMap<String, oneshot::Sender<Answer>>>,
    writer: Mutex<Connection>,
    database: PathBuf,
    data_dir: PathBuf,
    open_screens: Arc<tokio::sync::Mutex<BTreeSet<String>>>,
    busy: watch::Sender<usize>,
}

impl Context {
    pub(crate) fn new(
        app: App,
        outgoing: mpsc::UnboundedSender<Envelope>,
        writer: Connection,
        database: PathBuf,
        data_dir: PathBuf,
        busy: watch::Sender<usize>,
    ) -> Self {
        Context(Arc::new(Shared {
            app,
            outgoing,
            pending: Mutex::new(HashMap::new()),
            writer: Mutex::new(writer),
            database,
            data_dir,
            open_screens: Arc::new(tokio::sync::Mutex::new(BTreeSet::new())),
            busy,
        }))
    }

    /// `$AIO_DATA`: the app's own folder.
    pub fn data_dir(&self) -> &Path {
        &self.0.data_dir
    }

    /// Sends a request to a connector or the runner and waits for its answer.
    pub async fn request(&self, to: &str, message: &str, body: Value) -> Answer {
        let envelope = Envelope::request(new_id(), to, message, body);
        let (answer, answered) = oneshot::channel();
        lock(&self.0.pending).insert(envelope.id.clone(), answer);
        self.send(envelope);
        answered
            .await
            .unwrap_or_else(|_| Err(EnvelopeError::new(ErrorCode::Unavailable, "the runner connection closed")))
    }

    /// [`Context::request`] with typed bodies.
    pub async fn call<B: Serialize, R: DeserializeOwned>(&self, to: &str, message: &str, body: &B) -> Result<R, Error> {
        let body = serde_json::to_value(body).map_err(|error| Error::Invalid(error.to_string()))?;
        let answer = self.request(to, message, body).await?;
        serde_json::from_value(answer).map_err(|_| unexpected_shape(&format!("the answer to {message}")))
    }

    /// Reads the app's copy through a connection of its own.
    pub async fn read<T, F>(&self, read: F) -> Result<T, Error>
    where
        T: Send + 'static,
        F: FnOnce(&Connection) -> Result<T, Error> + Send + 'static,
    {
        let database = self.0.database.clone();
        blocking(move || read(&open_reader(&database)?)).await
    }

    /// Runs `change` in one transaction on the writer connection, commits it, then sends
    /// every open screen again. The closure cannot await, so no transaction is held
    /// across a wait.
    pub async fn write<T, F>(&self, change: F) -> Result<T, Error>
    where
        T: Send + 'static,
        F: FnOnce(&Transaction<'_>) -> Result<T, Error> + Send + 'static,
    {
        let shared = self.0.clone();
        let value = blocking(move || {
            let mut writer = lock(&shared.writer);
            let transaction = writer.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let value = change(&transaction)?;
            transaction.commit()?;
            Ok::<T, Error>(value)
        })
        .await?;
        self.refresh_open_screens().await;
        Ok(value)
    }

    pub(crate) fn app(&self) -> &App {
        &self.0.app
    }

    pub(crate) fn send(&self, envelope: Envelope) {
        if self.0.outgoing.send(envelope).is_err() {
            log("the socket writer has stopped; a message was dropped");
        }
    }

    pub(crate) fn answer_pending(&self, response: Envelope) {
        let Some(answer) = response.reply_to.as_ref().and_then(|id| lock(&self.0.pending).remove(id)) else {
            log(&format!("an answer to no pending request: {}", response.message));
            return;
        };
        let outcome = match response.error {
            Some(error) => Err(error),
            None => Ok(response.body.unwrap_or(Value::Null)),
        };
        // The asking task may have stopped waiting; then nobody needs the answer.
        let _ = answer.send(outcome);
    }

    /// Ends every waiting request with `unavailable`, once the runner connection is gone.
    pub(crate) fn fail_pending(&self) {
        lock(&self.0.pending).clear();
    }

    pub(crate) async fn lock_open_screens(&self) -> OwnedMutexGuard<BTreeSet<String>> {
        self.0.open_screens.clone().lock_owned().await
    }

    /// Answers `screen.open` and marks the screen open, while `open_screens` is held so no
    /// write's `screen.update` for it can go out before this answer.
    pub(crate) async fn open_screen(&self, request: Envelope, mut open_screens: OwnedMutexGuard<BTreeSet<String>>) {
        let outcome = async {
            let screen: ScreenRef = parse_body(&request)?;
            let document = self.render(&screen.screen).await?;
            open_screens.insert(screen.screen);
            serde_json::to_value(document).map_err(|error| Error::Invalid(error.to_string()))
        }
        .await;
        if let Err(error) = &outcome {
            log(&format!("screen.open failed: {error}"));
        }
        self.send(Envelope::response(new_id(), &request, outcome.map_err(|error| error.to_envelope_error())));
    }

    async fn render(&self, screen: &str) -> Result<ScreenDocument, Error> {
        let (render, params) = self
            .app()
            .find_screen(screen)
            .ok_or_else(|| Error::NotFound(format!("no route for {screen}")))?;
        let mut document = self.read(move |connection| render(connection, &params)).await?;
        document.screen = screen.to_string();
        Ok(document)
    }

    async fn refresh_open_screens(&self) {
        let open_screens = self.0.open_screens.lock().await;
        for screen in open_screens.iter() {
            match self.render(screen).await {
                Ok(document) => {
                    let update = ScreenUpdate { screen: screen.clone(), document };
                    let body = serde_json::to_value(update).expect("a screen document serialises");
                    self.send(Envelope::event(new_id(), RUNNER, SCREEN_UPDATE, body));
                }
                Err(error) => log(&format!("an open screen could not be drawn again: {error}")),
            }
        }
    }

    /// Runs `work` in the background, counted as busy until it ends (the test kit waits
    /// for the count to reach zero).
    pub(crate) fn spawn_counted<F>(&self, work: F)
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let counted = self.count_busy();
        tokio::spawn(async move {
            work.await;
            drop(counted);
        });
    }

    pub(crate) fn count_busy(&self) -> BusyCount {
        self.0.busy.send_modify(|busy| *busy += 1);
        BusyCount(self.0.busy.clone())
    }
}

/// Counts one piece of background work as running until dropped, also when it panics.
pub(crate) struct BusyCount(watch::Sender<usize>);

impl Drop for BusyCount {
    fn drop(&mut self) {
        self.0.send_modify(|busy| *busy -= 1);
    }
}

pub(crate) fn new_id() -> String {
    uuid::Uuid::now_v7().to_string()
}

pub(crate) fn parse_body<T: DeserializeOwned>(envelope: &Envelope) -> Result<T, Error> {
    let body = envelope.body.clone().unwrap_or(Value::Null);
    serde_json::from_value(body).map_err(|_| unexpected_shape(&format!("the {} body", envelope.message)))
}

/// serde's own message quotes the value it choked on, which may be mail content, so it is
/// never passed on.
pub(crate) fn unexpected_shape(what: &str) -> Error {
    Error::Invalid(format!("{what} does not have the expected shape"))
}

/// A panic in a writer or reader closure must not leave the lock unusable: the
/// transaction it held was rolled back when it unwound.
fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

async fn blocking<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
    match tokio::task::spawn_blocking(work).await {
        Ok(value) => value,
        Err(error) => std::panic::resume_unwind(error.into_panic()),
    }
}
