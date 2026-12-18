//! A WebSocket over any byte stream, driven by hand.
//!
//! tokio-tungstenite's stream is read and written through the `futures` traits, and
//! `futures-util` is not an approved dependency. So tokio-tungstenite does only the HTTP
//! upgrade, and [`WebSocketCodec`] feeds tungstenite's protocol state machine with bytes:
//! the caller reads from and writes to the socket, the codec turns bytes into messages and
//! messages into bytes.

use std::collections::VecDeque;
use std::io::{self, Read, Write};

use tokio::io::{AsyncRead, AsyncWrite};
use tokio_tungstenite::tungstenite::handshake::server::{ErrorResponse, Request, Response};
use tokio_tungstenite::tungstenite::http::StatusCode;
use tokio_tungstenite::tungstenite::protocol::{Role, WebSocketConfig, WebSocketContext};
use tokio_tungstenite::tungstenite::{Error, Message};

/// SPEC 4: a WebSocket message is at most 16 MiB.
pub const MAX_MESSAGE_BYTES: usize = 16 << 20;

/// Accepts the HTTP upgrade for `path` and hands the stream back for [`WebSocketCodec`].
/// A client sends no frame before it has read the server's 101 answer, so no WebSocket
/// bytes are left behind in the handshake's buffer.
pub async fn accept<S>(stream: S, path: &str) -> Result<S, Error>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let only_path = |request: &Request, response: Response| -> Result<Response, ErrorResponse> {
        if request.uri().path() == path {
            Ok(response)
        } else {
            let mut not_found = ErrorResponse::new(None);
            *not_found.status_mut() = StatusCode::NOT_FOUND;
            Err(not_found)
        }
    };
    let socket = tokio_tungstenite::accept_hdr_async(stream, only_path).await?;
    Ok(socket.into_inner())
}

/// The client side of [`accept`], for tests and tools.
pub async fn connect<S>(stream: S, url: &str) -> Result<S, Error>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let (socket, _response) = tokio_tungstenite::client_async(url, stream).await?;
    Ok(socket.into_inner())
}

#[derive(Debug, PartialEq)]
pub enum Received {
    Text(String),
    /// The peer closed the WebSocket; nothing more will arrive.
    Closed,
}

pub struct WebSocketCodec {
    context: WebSocketContext,
    buffers: Buffers,
}

impl WebSocketCodec {
    pub fn new(role: Role) -> Self {
        let config = WebSocketConfig::default()
            .max_message_size(Some(MAX_MESSAGE_BYTES))
            .max_frame_size(Some(MAX_MESSAGE_BYTES));
        Self { context: WebSocketContext::new(role, Some(config)), buffers: Buffers::default() }
    }

    /// Takes bytes read from the socket and returns the messages they complete. Pings are
    /// answered through [`Self::take_outgoing`]; binary messages are not part of the link.
    pub fn receive(&mut self, bytes: &[u8]) -> Result<Vec<Received>, Error> {
        self.buffers.incoming.extend(bytes);
        let mut received = Vec::new();
        loop {
            match self.context.read(&mut self.buffers) {
                Ok(Message::Text(text)) => received.push(Received::Text(text.as_str().to_owned())),
                Ok(Message::Close(_)) | Err(Error::ConnectionClosed | Error::AlreadyClosed) => {
                    // Writes the close reply the context queued, if any; the connection is
                    // over either way, so a failure here changes nothing.
                    let _ = self.context.flush(&mut self.buffers);
                    received.push(Received::Closed);
                    return Ok(received);
                }
                Ok(_) => {}
                Err(Error::Io(error)) if error.kind() == io::ErrorKind::WouldBlock => break,
                Err(error) => return Err(error),
            }
        }
        self.context.flush(&mut self.buffers)?;
        Ok(received)
    }

    pub fn send(&mut self, text: String) -> Result<(), Error> {
        self.context.write(&mut self.buffers, Message::text(text))?;
        self.context.flush(&mut self.buffers)
    }

    /// The bytes to write to the socket now.
    pub fn take_outgoing(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.buffers.outgoing)
    }
}

/// What tungstenite reads from and writes to: bytes the caller received, and bytes for the
/// caller to send. Reading an empty buffer says "would block", which tungstenite expects
/// from a non-blocking socket and resumes from on the next call.
#[derive(Default)]
struct Buffers {
    incoming: VecDeque<u8>,
    outgoing: Vec<u8>,
}

impl Read for Buffers {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        if self.incoming.is_empty() {
            return Err(io::ErrorKind::WouldBlock.into());
        }
        self.incoming.read(into)
    }
}

impl Write for Buffers {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.outgoing.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pass(from: &mut WebSocketCodec, to: &mut WebSocketCodec) -> Vec<Received> {
        to.receive(&from.take_outgoing()).unwrap()
    }

    #[test]
    fn carries_text_both_ways_even_in_pieces() {
        let (mut client, mut server) = (WebSocketCodec::new(Role::Client), WebSocketCodec::new(Role::Server));
        client.send("hello".into()).unwrap();
        let bytes = client.take_outgoing();
        let (first, rest) = bytes.split_at(3);
        assert_eq!(server.receive(first).unwrap(), vec![]);
        assert_eq!(server.receive(rest).unwrap(), vec![Received::Text("hello".into())]);
        server.send("welcome".into()).unwrap();
        assert_eq!(pass(&mut server, &mut client), vec![Received::Text("welcome".into())]);
    }

    #[test]
    fn answers_a_ping_with_a_pong() {
        let (mut client, mut server) = (WebSocketCodec::new(Role::Client), WebSocketCodec::new(Role::Server));
        client.context.write(&mut client.buffers, Message::Ping(vec![7].into())).unwrap();
        client.context.flush(&mut client.buffers).unwrap();
        assert_eq!(pass(&mut client, &mut server), vec![]);
        let pong = server.take_outgoing();
        assert!(!pong.is_empty());
        client.buffers.incoming.extend(pong);
        assert_eq!(client.context.read(&mut client.buffers).unwrap(), Message::Pong(vec![7].into()));
    }

    #[test]
    fn reports_a_close() {
        let (mut client, mut server) = (WebSocketCodec::new(Role::Client), WebSocketCodec::new(Role::Server));
        client.context.close(&mut client.buffers, None).unwrap();
        assert_eq!(pass(&mut client, &mut server), vec![Received::Closed]);
    }

    #[test]
    fn refuses_a_message_over_16_mib() {
        let (mut client, mut server) = (WebSocketCodec::new(Role::Client), WebSocketCodec::new(Role::Server));
        client.send("x".repeat(MAX_MESSAGE_BYTES + 1)).unwrap();
        assert!(server.receive(&client.take_outgoing()).is_err());
    }
}
