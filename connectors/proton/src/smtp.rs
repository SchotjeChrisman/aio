//! Sending a draft over SMTP (SPEC 8.1 `send`): Bridge's SMTP with STARTTLS pinned to its
//! certificate, or plain SMTP for the development stand-in. lettre writes the message and
//! speaks SMTP once the connection is up.
//!
//! STARTTLS is done here rather than by lettre, because lettre 0.11 verifies certificates
//! only against root certificates through WebPKI, which refuses Bridge's self-signed
//! certificate (see pinned_tls.rs); the upgraded stream is handed to lettre.

use std::io;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};

use aio_protocol::mail::{DraftAddress, MailDraft};
use lettre::Address;
use lettre::message::header::ContentType;
use lettre::message::{Mailbox, Message};
use lettre::transport::smtp::authentication::{Credentials, Mechanism};
use lettre::transport::smtp::client::{AsyncSmtpConnection, AsyncTokioStream};
use lettre::transport::smtp::extension::ClientId;
use rustls::pki_types::ServerName;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, ReadBuf};
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;
use tokio_rustls::client::TlsStream;

use crate::error::Error;

/// What the client introduces itself as in EHLO; it names no host.
const HELLO_NAME: &str = "aio";
/// SMTP's longest reply line is 512 bytes (RFC 5321 4.5.3.1.5); a little slack for servers
/// that run over.
const LONGEST_REPLY_LINE: usize = 2048;
/// What lettre reads first, standing in for the greeting the server sent before STARTTLS.
const GREETING_AFTER_STARTTLS: &[u8] = b"220 after STARTTLS\r\n";

#[derive(Clone, Debug)]
pub struct SmtpLogin {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub password: String,
    /// STARTTLS trusting only this configuration's certificate; `None` stays plain.
    pub tls: Option<Arc<rustls::ClientConfig>>,
}

/// A mail ready to go: its envelope and bytes, made before anything is sent.
pub struct Outgoing {
    message: Message,
}

/// What the server said to the mail.
#[derive(Debug, PartialEq)]
pub enum Delivery {
    /// 250 after the message: the server took it (SPEC 7.2's "applied").
    Accepted,
    /// The server answered with an error code, so it did not take the mail.
    Rejected(String),
}

/// Writes `draft` as a plain text mail from `from`. `message_id` is used as given, without
/// angle brackets. Addresses that are not valid are refused here, before any connection.
pub fn compose(draft: &MailDraft, from: &str, message_id: &str) -> Result<Outgoing, Error> {
    let from: Address = from
        .parse()
        .map_err(|_| Error::Invalid(format!("the account's address {from} is not valid")))?;
    let mut builder = Message::builder()
        .from(Mailbox::new(None, from))
        .subject(draft.subject.as_str())
        .message_id(Some(format!("<{message_id}>")))
        .header(ContentType::TEXT_PLAIN);
    for recipient in &draft.to {
        builder = builder.to(mailbox(recipient)?);
    }
    for recipient in &draft.cc {
        builder = builder.cc(mailbox(recipient)?);
    }
    for recipient in &draft.bcc {
        builder = builder.bcc(mailbox(recipient)?);
    }
    if let Some(answered) = &draft.in_reply_to {
        builder = builder.in_reply_to(format!("<{answered}>"));
    }
    if !draft.references.is_empty() {
        let references: Vec<String> = draft
            .references
            .iter()
            .map(|reference| format!("<{reference}>"))
            .collect();
        builder = builder.references(references.join(" "));
    }
    let message = builder.body(draft.text.clone()).map_err(|error| {
        Error::Invalid(format!("the draft cannot be written as a mail: {error}"))
    })?;
    Ok(Outgoing { message })
}

fn mailbox(recipient: &DraftAddress) -> Result<Mailbox, Error> {
    let address: Address = recipient
        .address
        .trim()
        .parse()
        .map_err(|_| Error::Invalid(format!("{} is not a mail address", recipient.address)))?;
    Ok(Mailbox::new(recipient.name.clone(), address))
}

/// A logged-in SMTP connection, ready to take one mail.
pub struct SmtpSession {
    connection: AsyncSmtpConnection,
}

/// Connects, upgrades with STARTTLS when the login says so, and logs in. Nothing about a
/// mail has been sent when this returns.
pub async fn connect(login: &SmtpLogin) -> Result<SmtpSession, Error> {
    let stream = TcpStream::connect((login.host.as_str(), login.port)).await?;
    let hello = ClientId::Domain(HELLO_NAME.into());
    let mut connection = match &login.tls {
        Some(tls) => {
            let upgraded = start_tls(stream, &login.host, tls.clone()).await?;
            AsyncSmtpConnection::connect_with_transport(Box::new(upgraded), &hello).await
        }
        None => AsyncSmtpConnection::connect_with_transport(Box::new(stream), &hello).await,
    }
    .map_err(smtp_error)?;
    if connection
        .server_info()
        .get_auth_mechanism(&[Mechanism::Plain, Mechanism::Login])
        .is_some()
    {
        let credentials = Credentials::new(login.user.clone(), login.password.clone());
        connection
            .auth(&[Mechanism::Plain, Mechanism::Login], &credentials)
            .await
            .map_err(smtp_error)?;
    }
    Ok(SmtpSession { connection })
}

impl SmtpSession {
    /// Sends the mail. An error reply is a rejection; any other failure leaves it unknown
    /// whether the server took the mail, and comes back as an `Err`.
    pub async fn send(mut self, outgoing: &Outgoing) -> Result<Delivery, Error> {
        let sent = self
            .connection
            .send(outgoing.message.envelope(), &outgoing.message.formatted())
            .await;
        let delivery = match sent {
            Ok(_) => Delivery::Accepted,
            Err(error) if error.is_permanent() || error.is_transient() => {
                Delivery::Rejected(error.to_string())
            }
            Err(error) => return Err(smtp_error(error)),
        };
        // The mail's fate is settled; a failed goodbye changes nothing.
        let _ = self.connection.quit().await;
        Ok(delivery)
    }
}

fn smtp_error(error: lettre::transport::smtp::Error) -> Error {
    Error::Smtp(error.to_string())
}

/// Reads the greeting, says EHLO, asks for STARTTLS and shakes hands. Replies are read one
/// byte at a time, so nothing the server sent in plain text is left over to be read as if
/// it came through TLS.
async fn start_tls(
    mut stream: TcpStream,
    host: &str,
    tls: Arc<rustls::ClientConfig>,
) -> Result<Greeted, Error> {
    expect_reply(&mut stream, "220").await?;
    stream
        .write_all(format!("EHLO {HELLO_NAME}\r\n").as_bytes())
        .await?;
    expect_reply(&mut stream, "250").await?;
    stream.write_all(b"STARTTLS\r\n").await?;
    expect_reply(&mut stream, "220").await?;
    // The pinned verifier ignores the name; it only has to be well formed.
    let name = ServerName::try_from(host.to_string())
        .map_err(|_| Error::Invalid(format!("{host} is not a host name")))?;
    let upgraded = TlsConnector::from(tls).connect(name, stream).await?;
    Ok(Greeted {
        greeting: GREETING_AFTER_STARTTLS,
        stream: upgraded,
    })
}

/// Reads one reply, every line of it, and checks its code.
async fn expect_reply(stream: &mut TcpStream, code: &str) -> Result<(), Error> {
    loop {
        let line = read_line(stream).await?;
        if !line.starts_with(code) {
            return Err(Error::Smtp(format!(
                "the server answered {line:?}, not {code}"
            )));
        }
        // "250-" goes on, "250 " is the last line.
        if line.as_bytes().get(code.len()) != Some(&b'-') {
            return Ok(());
        }
    }
}

async fn read_line(stream: &mut TcpStream) -> Result<String, Error> {
    let mut line = Vec::new();
    while !line.ends_with(b"\r\n") {
        if line.len() > LONGEST_REPLY_LINE {
            return Err(Error::Smtp("the server sent an over-long reply".into()));
        }
        line.push(stream.read_u8().await?);
    }
    line.truncate(line.len() - 2);
    Ok(String::from_utf8_lossy(&line).into_owned())
}

/// The TLS stream after STARTTLS, which first yields a stand-in greeting: lettre reads a
/// greeting before its EHLO, and after STARTTLS the server sends none (RFC 3207).
#[derive(Debug)]
struct Greeted {
    greeting: &'static [u8],
    stream: TlsStream<TcpStream>,
}

impl AsyncRead for Greeted {
    fn poll_read(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        if !self.greeting.is_empty() {
            let count = self.greeting.len().min(buffer.remaining());
            buffer.put_slice(&self.greeting[..count]);
            self.greeting = &self.greeting[count..];
            return Poll::Ready(Ok(()));
        }
        Pin::new(&mut self.stream).poll_read(context, buffer)
    }
}

impl AsyncWrite for Greeted {
    fn poll_write(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        data: &[u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.stream).poll_write(context, data)
    }

    fn poll_flush(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_flush(context)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_shutdown(context)
    }
}

impl AsyncTokioStream for Greeted {
    fn peer_addr(&self) -> io::Result<SocketAddr> {
        self.stream.get_ref().0.peer_addr()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn address(address: &str) -> DraftAddress {
        DraftAddress {
            name: None,
            address: address.into(),
        }
    }

    fn draft() -> MailDraft {
        MailDraft {
            to: vec![DraftAddress {
                name: Some("Ada Lovelace".into()),
                address: "ada@example.org".into(),
            }],
            cc: vec![address("grace@example.org")],
            bcc: vec![address("hidden@example.org")],
            subject: "Re: Plans".into(),
            text: "See you at ten.".into(),
            in_reply_to: Some("b@example.org".into()),
            references: vec!["a@example.org".into(), "b@example.org".into()],
        }
    }

    #[test]
    fn a_reply_carries_its_threading_headers_and_hides_bcc() {
        let outgoing = compose(&draft(), "me@example.org", "0193-id@example.org").unwrap();
        let text = String::from_utf8(outgoing.message.formatted()).unwrap();
        assert!(text.contains("From: me@example.org\r\n"), "{text}");
        assert!(
            text.contains("To: \"Ada Lovelace\" <ada@example.org>\r\n"),
            "{text}"
        );
        assert!(text.contains("Cc: grace@example.org\r\n"), "{text}");
        assert!(text.contains("In-Reply-To: <b@example.org>\r\n"), "{text}");
        assert!(
            text.contains("References: <a@example.org> <b@example.org>\r\n"),
            "{text}"
        );
        assert!(
            text.contains("Message-ID: <0193-id@example.org>\r\n"),
            "{text}"
        );
        assert!(
            !text.contains("hidden@example.org"),
            "Bcc stays out of the message: {text}"
        );
        let recipients: Vec<String> = outgoing
            .message
            .envelope()
            .to()
            .iter()
            .map(|address| address.to_string())
            .collect();
        assert_eq!(
            recipients,
            ["ada@example.org", "grace@example.org", "hidden@example.org"]
        );
    }

    #[test]
    fn a_recipient_that_is_not_an_address_is_refused_before_sending() {
        let mut draft = draft();
        draft.to.push(address("not an address"));
        assert!(matches!(
            compose(&draft, "me@example.org", "x@example.org"),
            Err(Error::Invalid(_))
        ));
    }
}
