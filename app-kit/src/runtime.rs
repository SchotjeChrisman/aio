//! The app's connection to the runner: registering, reading envelopes and routing each to
//! its handler, and writing the app's own envelopes one line at a time.

use std::path::{Path, PathBuf};

use aio_protocol::envelope::{Envelope, EnvelopeError, EnvelopeKind, ErrorCode, PROTOCOL_VERSION, RUNNER};
use aio_protocol::process::{ActionOutcome, ActionRequest, Register, ScreenRef};
use aio_protocol::link::ActionStatus;
use serde::de::DeserializeOwned;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;
use tokio::sync::{mpsc, watch};

use crate::app::App;
use crate::context::{new_id, parse_body, unexpected_shape};
use crate::database::{DATABASE_FILE, open_writer};
use crate::messages::{ACTION, REGISTER, SCREEN_CLOSE, SCREEN_OPEN};
use crate::{Context, Error, log};

const SOCKET_VARIABLE: &str = "AIO_SOCKET";
const DATA_VARIABLE: &str = "AIO_DATA";
const CONFIG_FILE: &str = "config.json";

/// Runs the app on the socket the runner gave it until the runner closes it.
pub async fn run(app: App) -> Result<(), Error> {
    let socket = environment_path(SOCKET_VARIABLE)?;
    let stream = UnixStream::connect(&socket).await?;
    let (busy, _) = watch::channel(0);
    serve(app, stream, data_dir()?, busy).await
}

/// `$AIO_DATA`, the app's own folder.
pub fn data_dir() -> Result<PathBuf, Error> {
    environment_path(DATA_VARIABLE)
}

/// The app's settings, `config.json` in its folder.
pub fn read_config<T: DeserializeOwned>(data_dir: &Path) -> Result<T, Error> {
    let text = std::fs::read_to_string(data_dir.join(CONFIG_FILE))?;
    serde_json::from_str(&text).map_err(|_| unexpected_shape(CONFIG_FILE))
}

fn environment_path(variable: &str) -> Result<PathBuf, Error> {
    std::env::var_os(variable)
        .map(PathBuf::from)
        .ok_or_else(|| Error::Invalid(format!("{variable} is not set")))
}

/// `busy` counts background work, for the test kit.
pub(crate) async fn serve<S>(app: App, stream: S, data_dir: PathBuf, busy: watch::Sender<usize>) -> Result<(), Error>
where
    S: AsyncRead + AsyncWrite + Send + 'static,
{
    let database = data_dir.join(DATABASE_FILE);
    let writer = open_writer(&database, &app.migrations)?;
    let (reading, writing) = tokio::io::split(stream);
    let (outgoing, queue) = mpsc::unbounded_channel();
    let context = Context::new(app, outgoing, writer, database, data_dir, busy);
    let starting = context.count_busy();
    let mut writing_task = tokio::spawn(write_lines(writing, queue));
    let mut reading_task = tokio::spawn(read_lines(reading, context.clone()));

    let registration = serde_json::to_value(register_body(context.app())).expect("a registration serialises");
    context.request(RUNNER, REGISTER, registration).await?;
    start_background_tasks(&context);
    drop(starting);

    let stopped = tokio::select! {
        reading = &mut reading_task => reading,
        writing = &mut writing_task => writing,
    };
    reading_task.abort();
    writing_task.abort();
    match stopped {
        Ok(result) => result,
        Err(error) => std::panic::resume_unwind(error.into_panic()),
    }
}

fn register_body(app: &App) -> Register {
    Register {
        name: app.name.clone(),
        version: app.version.clone(),
        protocol: PROTOCOL_VERSION,
        app: Some(app.registration.clone()),
        connector: None,
    }
}

fn start_background_tasks(context: &Context) {
    for task in &context.app().start_tasks {
        let run = task(context.clone());
        context.spawn_counted(async move { report_failure("start task", run.await) });
    }
    for (period, task) in &context.app().repeating_tasks {
        let (context, period, task) = (context.clone(), *period, task.clone());
        tokio::spawn(async move {
            let mut ticks = tokio::time::interval_at(tokio::time::Instant::now() + period, period);
            loop {
                ticks.tick().await;
                let counted = context.count_busy();
                report_failure("repeating task", task(context.clone()).await);
                drop(counted);
            }
        });
    }
}

pub(crate) async fn write_lines<W: AsyncWrite>(writing: W, mut queue: mpsc::UnboundedReceiver<Envelope>) -> Result<(), Error> {
    tokio::pin!(writing);
    while let Some(envelope) = queue.recv().await {
        let mut line = serde_json::to_vec(&envelope).expect("an envelope serialises");
        line.push(b'\n');
        writing.write_all(&line).await?;
        writing.flush().await?;
    }
    Ok(())
}

async fn read_lines<R: AsyncRead + Unpin>(reading: R, context: Context) -> Result<(), Error> {
    let mut lines = BufReader::new(reading).lines();
    let ended = loop {
        match lines.next_line().await {
            Ok(Some(line)) => dispatch(&context, &line).await,
            Ok(None) => break Ok(()),
            Err(error) => break Err(Error::Io(error)),
        }
    };
    context.fail_pending();
    ended
}

async fn dispatch(context: &Context, line: &str) {
    let Ok(envelope) = serde_json::from_str::<Envelope>(line) else {
        log("an unreadable line from the runner was skipped");
        return;
    };
    match envelope.kind {
        EnvelopeKind::Response => context.answer_pending(envelope),
        EnvelopeKind::Request => handle_request(context, envelope).await,
        EnvelopeKind::Event => handle_event(context, envelope).await,
    }
}

async fn handle_request(context: &Context, request: Envelope) {
    match request.message.as_str() {
        SCREEN_OPEN => {
            // Taken here, in arrival order, so a later close of the same screen waits for
            // this open to finish.
            let open_screens = context.lock_open_screens().await;
            let context = context.clone();
            tokio::spawn(async move { context.open_screen(request, open_screens).await });
        }
        ACTION => {
            let context = context.clone();
            tokio::spawn(async move { handle_action(context, request).await });
        }
        _ => {
            let unknown = EnvelopeError::new(ErrorCode::NotFound, format!("unknown request {}", request.message));
            context.send(Envelope::response(new_id(), &request, Err(unknown)));
        }
    }
}

async fn handle_action(context: Context, request: Envelope) {
    let outcome = run_action(&context, &request).await.map(|outcome| {
        serde_json::to_value(outcome).expect("an action outcome serialises")
    });
    context.send(Envelope::response(new_id(), &request, outcome.map_err(|error| error.to_envelope_error())));
}

async fn run_action(context: &Context, request: &Envelope) -> Result<ActionOutcome, Error> {
    let action: ActionRequest = parse_body(request)?;
    let handle = context
        .app()
        .actions
        .get(&action.action)
        .cloned()
        .ok_or_else(|| Error::NotFound(format!("action {}", action.action)))?;
    let name = action.action.clone();
    match handle(context.clone(), action).await {
        Ok(outcome) => Ok(outcome),
        Err(error) => {
            log(&format!("action {name} failed: {:?}", error.to_envelope_error().code));
            Ok(ActionOutcome { status: ActionStatus::Failed, reason: Some(error.to_string()) })
        }
    }
}

async fn handle_event(context: &Context, event: Envelope) {
    if event.message == SCREEN_CLOSE {
        match parse_body::<ScreenRef>(&event) {
            Ok(closed) => {
                context.lock_open_screens().await.remove(&closed.screen);
            }
            Err(error) => log(&format!("screen.close skipped: {error}")),
        }
        return;
    }
    let Some(handle) = context.app().events.get(&event.message).cloned() else {
        log(&format!("an event nobody listens to was skipped: {}", event.message));
        return;
    };
    let run = handle(context.clone(), event.body.unwrap_or_default());
    let message = event.message;
    context.spawn_counted(async move { report_failure(&message, run.await) });
}

fn report_failure(what: &str, result: Result<(), Error>) {
    if let Err(error) = result {
        log(&format!("{what} failed: {error}"));
    }
}
