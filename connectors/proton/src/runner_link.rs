//! The connector's Unix socket to the runner: newline-delimited envelopes (SPEC 5.1).

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

use aio_protocol::envelope::{Envelope, EnvelopeError, EnvelopeKind, ErrorCode};
use serde_json::Value;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;
use tokio::sync::{mpsc, oneshot};

use crate::error::log;

type Answer = Result<Value, EnvelopeError>;
type Pending = Arc<Mutex<HashMap<String, oneshot::Sender<Answer>>>>;

#[derive(Clone)]
pub struct RunnerLink {
    outgoing: mpsc::UnboundedSender<Envelope>,
    pending: Pending,
}

impl RunnerLink {
    /// Connects and starts reading and writing. Requests from the runner come out of the
    /// returned receiver, which closes when the runner closes the socket.
    pub async fn connect(socket: &Path) -> std::io::Result<(RunnerLink, mpsc::UnboundedReceiver<Envelope>)> {
        let stream = UnixStream::connect(socket).await?;
        Ok(Self::over(stream))
    }

    pub fn over<S: AsyncRead + AsyncWrite + Send + 'static>(stream: S) -> (RunnerLink, mpsc::UnboundedReceiver<Envelope>) {
        let (reading, writing) = tokio::io::split(stream);
        let (outgoing, queue) = mpsc::unbounded_channel();
        let (requests, incoming) = mpsc::unbounded_channel();
        let pending = Pending::default();
        tokio::spawn(write_lines(writing, queue));
        tokio::spawn(read_lines(reading, requests, pending.clone()));
        (RunnerLink { outgoing, pending }, incoming)
    }

    /// Sends a request and waits for its answer.
    pub async fn request(&self, to: &str, message: &str, body: Value) -> Answer {
        let envelope = Envelope::request(new_id(), to, message, body);
        let (answer, answered) = oneshot::channel();
        self.pending.lock().expect("the pending lock").insert(envelope.id.clone(), answer);
        self.send(envelope);
        answered
            .await
            .unwrap_or_else(|_| Err(EnvelopeError::new(ErrorCode::Unavailable, "the runner connection closed")))
    }

    pub fn send(&self, envelope: Envelope) {
        // A closed queue means the socket is gone; the read side ends the connector then.
        let _ = self.outgoing.send(envelope);
    }
}

pub fn new_id() -> String {
    uuid::Uuid::now_v7().to_string()
}

async fn write_lines<W: AsyncWrite>(writing: W, mut queue: mpsc::UnboundedReceiver<Envelope>) {
    tokio::pin!(writing);
    while let Some(envelope) = queue.recv().await {
        let mut line = serde_json::to_vec(&envelope).expect("an envelope serialises");
        line.push(b'\n');
        if let Err(error) = writing.write_all(&line).await.and(writing.flush().await) {
            log(&format!("writing to the runner failed: {error}"));
            return;
        }
    }
}

async fn read_lines<R: AsyncRead + Unpin>(reading: R, requests: mpsc::UnboundedSender<Envelope>, pending: Pending) {
    let mut lines = BufReader::new(reading).lines();
    loop {
        match lines.next_line().await {
            Ok(Some(line)) => route(&line, &requests, &pending),
            Ok(None) => break,
            Err(error) => {
                log(&format!("reading from the runner failed: {error}"));
                break;
            }
        }
    }
    // Dropping the waiting senders answers every open request with `unavailable`.
    pending.lock().expect("the pending lock").clear();
}

fn route(line: &str, requests: &mpsc::UnboundedSender<Envelope>, pending: &Pending) {
    let Ok(envelope) = serde_json::from_str::<Envelope>(line) else {
        log("an unreadable line from the runner was skipped");
        return;
    };
    match envelope.kind {
        EnvelopeKind::Request => {
            let _ = requests.send(envelope);
        }
        EnvelopeKind::Response => {
            let waiting = envelope.reply_to.as_ref().and_then(|id| pending.lock().expect("the pending lock").remove(id));
            match waiting {
                Some(waiting) => {
                    let answer = match envelope.error {
                        Some(error) => Err(error),
                        None => Ok(envelope.body.unwrap_or_default()),
                    };
                    let _ = waiting.send(answer);
                }
                None => log("an answer to no open request was skipped"),
            }
        }
        EnvelopeKind::Event => log(&format!("an event nobody listens to was skipped: {}", envelope.message)),
    }
}
