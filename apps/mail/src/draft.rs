//! The drafts a thread starts: a reply to its latest mail, a reply to everyone on it, and a
//! forward. Replies carry the threading headers (RFC 5322 3.6.4), so the sent copy joins
//! the same thread (store.rs `thread_root`).

use aio_protocol::mail::{DraftAddress, MailAddress, MailDraft, MailHeader};

const REPLY_PREFIX: &str = "Re: ";
const FORWARD_PREFIX: &str = "Fwd: ";

/// An empty new mail.
pub fn new_mail() -> MailDraft {
    MailDraft {
        to: Vec::new(),
        cc: Vec::new(),
        bcc: Vec::new(),
        subject: String::new(),
        text: String::new(),
        in_reply_to: None,
        references: Vec::new(),
    }
}

/// To the sender of `latest`, or to its recipients when the user sent it.
pub fn reply(latest: &MailHeader, me: &str) -> MailDraft {
    let to = if is_me(&latest.from, me) {
        latest.to.clone()
    } else {
        vec![latest.from.clone()]
    };
    MailDraft {
        to: addresses(&to),
        ..answer(latest)
    }
}

/// To the sender and everyone `latest` went to, without the user.
pub fn reply_all(latest: &MailHeader, me: &str) -> MailDraft {
    let mut to: Vec<MailAddress> = Vec::new();
    for address in std::iter::once(&latest.from).chain(&latest.to) {
        if !is_me(address, me) && !contains(&to, address) {
            to.push(address.clone());
        }
    }
    let mut cc: Vec<MailAddress> = Vec::new();
    for address in &latest.cc {
        if !is_me(address, me) && !contains(&to, address) && !contains(&cc, address) {
            cc.push(address.clone());
        }
    }
    MailDraft {
        to: addresses(&to),
        cc: addresses(&cc),
        ..answer(latest)
    }
}

/// `latest` quoted under a forward line, to no one yet. `sent` is its time as the screens
/// show it.
pub fn forward(latest: &MailHeader, text: &str, sent: &str) -> MailDraft {
    let quoted = format!(
        "\n\n---------- Forwarded message ----------\nFrom: {}\nDate: {sent}\nSubject: {}\n\n{text}",
        written(&latest.from),
        latest.subject,
    );
    MailDraft {
        subject: prefixed(FORWARD_PREFIX, &latest.subject),
        text: quoted,
        ..new_mail()
    }
}

/// The subject and threading headers of an answer to `latest`.
fn answer(latest: &MailHeader) -> MailDraft {
    let mut references = latest.references.clone();
    if references.is_empty() {
        references.extend(latest.in_reply_to.clone());
    }
    references.extend(latest.message_id.clone());
    MailDraft {
        subject: prefixed(REPLY_PREFIX, &latest.subject),
        in_reply_to: latest.message_id.clone(),
        references,
        ..new_mail()
    }
}

/// The root of the thread a draft answers, as store.rs `thread_root` finds it for the sent
/// copy; `None` for a mail that answers nothing.
pub fn answered_root(draft: &MailDraft) -> Option<String> {
    draft
        .references
        .first()
        .or(draft.in_reply_to.as_ref())
        .cloned()
}

pub fn is_me(address: &MailAddress, me: &str) -> bool {
    address.address.eq_ignore_ascii_case(me)
}

fn contains(addresses: &[MailAddress], address: &MailAddress) -> bool {
    addresses
        .iter()
        .any(|known| known.address.eq_ignore_ascii_case(&address.address))
}

fn addresses(addresses: &[MailAddress]) -> Vec<DraftAddress> {
    addresses
        .iter()
        .map(|address| DraftAddress {
            name: address.name.clone(),
            address: address.address.clone(),
        })
        .collect()
}

fn written(address: &MailAddress) -> String {
    match &address.name {
        Some(name) if !name.trim().is_empty() => format!("{name} <{}>", address.address),
        _ => address.address.clone(),
    }
}

/// `subject` with `prefix` in front, unless it already starts with it.
fn prefixed(prefix: &str, subject: &str) -> String {
    let already = subject
        .get(..prefix.len())
        .is_some_and(|start| start.eq_ignore_ascii_case(prefix));
    if already {
        subject.to_string()
    } else {
        format!("{prefix}{subject}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ME: &str = "me@example.org";

    fn address(name: Option<&str>, address: &str) -> MailAddress {
        MailAddress {
            name: name.map(Into::into),
            address: address.into(),
        }
    }

    fn header(from: MailAddress) -> MailHeader {
        MailHeader {
            id: "2".into(),
            folder: "INBOX".into(),
            message_id: Some("b@x".into()),
            in_reply_to: Some("a@x".into()),
            references: Vec::new(),
            from,
            to: vec![
                address(None, "ME@example.org"),
                address(Some("Sam"), "sam@example.org"),
            ],
            cc: vec![
                address(None, "jo@example.org"),
                address(Some("Sam"), "sam@example.org"),
            ],
            subject: "RE: Dinner".into(),
            date: "2026-12-14T09:00:00Z".into(),
            seen: true,
        }
    }

    fn written_addresses(addresses: &[DraftAddress]) -> Vec<&str> {
        addresses
            .iter()
            .map(|address| address.address.as_str())
            .collect()
    }

    #[test]
    fn a_reply_goes_to_the_sender_and_continues_the_references() {
        let draft = reply(&header(address(Some("Mara"), "mara@example.org")), ME);
        assert_eq!(written_addresses(&draft.to), ["mara@example.org"]);
        assert_eq!(draft.subject, "RE: Dinner", "an existing prefix is kept");
        assert_eq!(draft.in_reply_to.as_deref(), Some("b@x"));
        assert_eq!(
            draft.references,
            ["a@x", "b@x"],
            "In-Reply-To stands in for missing References"
        );
    }

    #[test]
    fn a_reply_to_the_users_own_mail_goes_to_its_recipients() {
        let draft = reply(&header(address(None, ME)), ME);
        assert_eq!(
            written_addresses(&draft.to),
            ["ME@example.org", "sam@example.org"]
        );
    }

    #[test]
    fn reply_all_reaches_everyone_once_and_never_the_user() {
        let draft = reply_all(&header(address(Some("Mara"), "mara@example.org")), ME);
        assert_eq!(
            written_addresses(&draft.to),
            ["mara@example.org", "sam@example.org"]
        );
        assert_eq!(written_addresses(&draft.cc), ["jo@example.org"]);
    }

    #[test]
    fn a_forward_quotes_the_mail_to_no_one_and_starts_a_new_thread() {
        let draft = forward(
            &header(address(Some("Mara"), "mara@example.org")),
            "See you.",
            "Mon 09:00",
        );
        assert!(draft.to.is_empty());
        assert_eq!(draft.subject, "Fwd: RE: Dinner");
        assert!(
            draft
                .text
                .contains("From: Mara <mara@example.org>\nDate: Mon 09:00\n"),
            "{}",
            draft.text
        );
        assert!(draft.text.ends_with("\n\nSee you."));
        assert_eq!(draft.in_reply_to, None);
        assert!(draft.references.is_empty());
    }
}
