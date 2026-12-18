//! Turning a message's raw header or whole message into the contract's types (SPEC 8.1).

use aio_protocol::mail::{MailAddress, MailHeader, MailMessage};
use mail_parser::{AddressList, DateTime, Message, MessageParser, PartKind};

/// When neither the Date header nor the INTERNALDATE can be read.
const UNKNOWN_DATE: &str = "1970-01-01T00:00:00Z";

/// What the folder knows about a message besides its content.
pub struct Listing<'a> {
    pub id: String,
    pub folder: &'a str,
    pub seen: bool,
    pub internal_date: Option<&'a str>,
}

pub fn header_from_raw_header(listing: Listing, raw_header: &[u8]) -> MailHeader {
    match MessageParser::new().parse_headers(raw_header) {
        Some(message) => header_from(listing, &message),
        None => header_from(listing, &Message::default()),
    }
}

pub fn message_from_raw(listing: Listing, raw: &[u8]) -> MailMessage {
    let parsed = MessageParser::new().parse(raw);
    let message = parsed.unwrap_or_default();
    let html = message
        .html_body()
        .find(|part| matches!(part.kind(), PartKind::Html))
        .and_then(|part| part.text())
        .map(|html| html.into_owned());
    // The text body list falls back to the HTML part, which body_text turns into text.
    let text = message.body_text(0).map(|text| text.into_owned()).unwrap_or_default();
    MailMessage { header: header_from(listing, &message), text, html }
}

fn header_from(listing: Listing, message: &Message) -> MailHeader {
    MailHeader {
        id: listing.id,
        folder: listing.folder.into(),
        message_id: message.message_id().map(Into::into),
        in_reply_to: message.in_reply_to().and_then(|ids| ids.first().map(Into::into)),
        references: message.references().map(|ids| ids.iter().map(Into::into).collect()).unwrap_or_default(),
        from: addresses(message.from()).into_iter().next().unwrap_or(MailAddress { name: None, address: String::new() }),
        to: addresses(message.to()),
        cc: addresses(message.cc()),
        subject: message.subject().unwrap_or_default().into(),
        date: date(message, listing.internal_date),
        seen: listing.seen,
    }
}

fn addresses(list: Option<AddressList>) -> Vec<MailAddress> {
    let Some(list) = list else { return Vec::new() };
    list.mailboxes()
        .filter_map(|mailbox| {
            Some(MailAddress { name: mailbox.name().map(Into::into), address: mailbox.address()?.into() })
        })
        .collect()
}

fn date(message: &Message, internal_date: Option<&str>) -> String {
    message
        .date()
        .or_else(|| internal_date.and_then(parse_internal_date))
        .map(|date| date.to_rfc3339())
        .unwrap_or_else(|| UNKNOWN_DATE.into())
}

/// INTERNALDATE is "17-Dec-2026 10:00:00 +0100": an RFC 5322 date once the two dashes of its
/// date part are spaces.
fn parse_internal_date(internal_date: &str) -> Option<DateTime> {
    DateTime::parse_rfc822(&internal_date.replacen('-', " ", 2))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listing() -> Listing<'static> {
        Listing { id: "7.3.INBOX".into(), folder: "INBOX", seen: true, internal_date: Some("05-Dec-2026 09:30:00 -0500") }
    }

    const REPLY: &[u8] = b"From: Orla Venn <orla.venn@example.org>\r\n\
To: Fixture Owner <fixture@example.org>, bram@example.org\r\n\
Cc: Suki Marlow <suki.marlow@example.org>\r\n\
Subject: Re: Plans\r\n\
Date: Thu, 03 Dec 2026 18:20:00 +0100\r\n\
Message-ID: <market.4@example.org>\r\n\
In-Reply-To: <market.3@example.org>\r\n\
References: <market.1@example.org> <market.3@example.org>\r\n\
\r\n\
See you there.\r\n";

    #[test]
    fn a_header_carries_addresses_threading_and_an_rfc3339_date() {
        let header = header_from_raw_header(listing(), REPLY);
        assert_eq!(header.id, "7.3.INBOX");
        assert_eq!(header.folder, "INBOX");
        assert_eq!(header.from, MailAddress { name: Some("Orla Venn".into()), address: "orla.venn@example.org".into() });
        assert_eq!(header.to.len(), 2);
        assert_eq!(header.to[1], MailAddress { name: None, address: "bram@example.org".into() });
        assert_eq!(header.cc[0].address, "suki.marlow@example.org");
        assert_eq!(header.subject, "Re: Plans");
        assert_eq!(header.date, "2026-12-03T18:20:00+01:00");
        assert_eq!(header.message_id.as_deref(), Some("market.4@example.org"));
        assert_eq!(header.in_reply_to.as_deref(), Some("market.3@example.org"));
        assert_eq!(header.references, ["market.1@example.org", "market.3@example.org"]);
        assert!(header.seen);
    }

    #[test]
    fn a_missing_date_header_falls_back_to_the_internal_date() {
        let header = header_from_raw_header(listing(), b"From: a@example.org\r\nSubject: x\r\n\r\n");
        assert_eq!(header.date, "2026-12-05T09:30:00-05:00");
        let unknown = Listing { internal_date: None, ..listing() };
        assert_eq!(header_from_raw_header(unknown, b"Subject: x\r\n\r\n").date, UNKNOWN_DATE);
    }

    #[test]
    fn a_plain_message_has_text_and_no_html() {
        let message = message_from_raw(listing(), REPLY);
        assert_eq!(message.text.trim_end(), "See you there.");
        assert_eq!(message.html, None);
    }

    #[test]
    fn an_html_only_message_gets_text_made_from_the_html() {
        let raw = b"From: a@example.org\r\nSubject: Letter\r\nContent-Type: text/html; charset=utf-8\r\n\r\n\
<html><body><h1>Letter</h1><p>Clean your <b>tools</b>.</p></body></html>\r\n";
        let message = message_from_raw(listing(), raw);
        assert!(message.html.as_deref().unwrap().contains("<b>tools</b>"));
        assert!(message.text.contains("Clean your tools."), "{:?}", message.text);
        assert!(!message.text.contains('<'));
    }

    #[test]
    fn a_multipart_message_with_an_attachment_keeps_its_text_part() {
        let raw = b"From: a@example.org\r\nSubject: Recipe\r\nMIME-Version: 1.0\r\n\
Content-Type: multipart/mixed; boundary=\"b\"\r\n\r\n\
--b\r\nContent-Type: text/plain\r\n\r\nThe recipe is attached.\r\n\
--b\r\nContent-Type: text/plain\r\nContent-Disposition: attachment; filename=\"bread.txt\"\r\n\r\n500 g flour\r\n\
--b--\r\n";
        let message = message_from_raw(listing(), raw);
        assert_eq!(message.text.trim_end(), "The recipe is attached.");
        assert_eq!(message.html, None);
    }
}
