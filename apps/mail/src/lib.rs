//! The Mail app: inbox, threads, read and unread.

mod body;
mod compose;
mod draft;
mod inbox;
mod mark_read;
mod schema;
mod send;
mod sign_in;
mod store;
mod sync;
mod thread;
pub mod time;

use std::sync::Arc;
use std::time::Duration;

use aio_app::App;
use aio_protocol::connector::NEEDS_USER;
use aio_protocol::mail;
use aio_protocol::process::AppRegistration;
use serde::Deserialize;

pub use mark_read::MARK_READ;
pub use send::{DESCRIBE_SEND, SEND, describe_send};
pub use sign_in::SIGN_IN;

pub const NAME: &str = "app-mail";
/// The Mail glyph's name in the client's glyph set.
const GLYPH: &str = "Mail";
const SYNC_PERIOD: Duration = Duration::from_secs(15 * 60);

/// `config.json` in the app's folder.
// ponytail: one account until linking in milestone 2.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// The process name of the mail connector ("conn-proton").
    pub connector: String,
    pub account: String,
    /// The user's own address, when `account` is not one: mails from it are the user's, and
    /// replies leave it out.
    #[serde(default)]
    pub address: Option<String>,
    /// The folder the server keeps sent mail in, synced so replies join their threads.
    #[serde(default = "default_sent_folder")]
    pub sent_folder: String,
}

/// Bridge's name for it.
const SENT_FOLDER: &str = "Sent";

fn default_sent_folder() -> String {
    SENT_FOLDER.to_string()
}

/// How the screens tell time: now, and the zone as a fixed offset.
// ponytail: the offset is taken once at start, so times are an hour off after a DST
// change until a restart; a real zone comes with client-side formatting or a tz crate.
#[derive(Clone, Copy)]
pub struct Clock {
    /// Seconds east of UTC.
    pub utc_offset: i64,
    /// Unix seconds.
    pub now: fn() -> i64,
}

pub struct Mail {
    config: Config,
    clock: Clock,
    /// Syncs and flag changes run one at a time, so a sync that read the flags before a
    /// change cannot store them over it.
    exclusive: tokio::sync::Mutex<()>,
}

impl Mail {
    fn own_address(&self) -> &str {
        self.config.address.as_deref().unwrap_or(&self.config.account)
    }
}

pub fn app(config: Config, clock: Clock) -> App {
    let mail = Arc::new(Mail { config, clock, exclusive: tokio::sync::Mutex::new(()) });
    let registration = AppRegistration {
        title: "Mail".into(),
        glyph: GLYPH.into(),
        start: "mail/inbox".into(),
        actions: Vec::new(),
    };
    let (on_inbox, on_thread, on_mark, on_sign_in, on_needs_user) =
        (mail.clone(), mail.clone(), mail.clone(), mail.clone(), mail.clone());
    let (on_new, on_compose, on_send) = (mail.clone(), mail.clone(), mail.clone());
    let (on_start, on_timer, on_change) = (mail.clone(), mail.clone(), mail);
    App::new(NAME, env!("CARGO_PKG_VERSION"), registration)
        .migrations(&schema::MIGRATIONS)
        .screen("inbox", move |connection, params| inbox::inbox_screen(&on_inbox, connection, params))
        .screen("thread/{id}", move |connection, params| thread::thread_screen(&on_thread, connection, params))
        .screen("compose", move |connection, params| compose::compose_screen(&on_new, connection, params))
        .screen("compose/{mode}/{thread}", move |connection, params| {
            compose::compose_screen(&on_compose, connection, params)
        })
        .action(send::declaration(), move |context, action| {
            let mail = on_send.clone();
            async move { send::send(context, &mail, action).await }
        })
        .action(mark_read::declaration(), move |context, action| {
            let mail = on_mark.clone();
            async move { mark_read::mark_read(context, &mail, action).await }
        })
        .action(sign_in::declaration(), move |context, action| {
            let mail = on_sign_in.clone();
            async move { sign_in::sign_in(context, &mail, action).await }
        })
        .on_event(NEEDS_USER, move |context, event| {
            let mail = on_needs_user.clone();
            async move { sign_in::on_needs_user(context, &mail, event).await }
        })
        .on_start(move |context| {
            let mail = on_start.clone();
            async move { sync::sync_at_start(context, &mail).await }
        })
        .every(SYNC_PERIOD, move |context| {
            let mail = on_timer.clone();
            async move { sync::sync_all(context, &mail).await }
        })
        .on_event(mail::CHANGED, move |context, event| {
            let mail = on_change.clone();
            async move { sync::sync_on_change(context, &mail, event).await }
        })
}
