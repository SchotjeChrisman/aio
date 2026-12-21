//! The one account the connector serves: its mail once Bridge's IMAP password is known, and
//! until then the sign-in through Bridge whose steps the user answers in the Mail app
//! (SPEC 8.6). The password is kept with `secret.put` (Rule 4), so a restart needs no step.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use aio_protocol::connector::{LINK, LinkAnswer, LinkRequest, NEEDS_USER, NeedsUser};
use aio_protocol::envelope::{Envelope, EnvelopeError, ErrorCode, RUNNER};
use aio_protocol::mail::{CHANGED, MailChanged};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use tokio::sync::OnceCell;

use crate::bridge;
use crate::config::Config;
use crate::error::Error;
use crate::imap::{Extensions, ImapLogin};
use crate::inbox_watch::{INBOX, watch_inbox};
use crate::mail_service::{MailService, Sending};
use crate::runner_link::{RunnerLink, new_id};
use crate::sign_in::{Progress, SignIn};
use crate::smtp::SmtpLogin;

const SECRET_GET: &str = "secret.get";
const SECRET_PUT: &str = "secret.put";
const PASSWORD_KEY: &str = "imap_password";
/// An event with no addressee goes to every app the connector serves.
const EVERY_APP: &str = "";
/// Every extension sync can use; the server's offer narrows it (Bridge offers neither, so
/// sync compares snapshots and the app's 15-minute sync is the full flag check of SPEC 6).
const ALL_EXTENSIONS: Extensions = Extensions {
    condstore: true,
    qresync: true,
};

pub struct Account {
    config: Config,
    data_dir: PathBuf,
    link: RunnerLink,
    mail: OnceCell<Arc<MailService>>,
    /// Held across each answer, so the user's answers reach Bridge one at a time.
    sign_in: tokio::sync::Mutex<Option<SignIn>>,
    /// The step the user has to answer, while there is one.
    prompt: Mutex<Option<NeedsUser>>,
}

impl Account {
    pub fn new(config: Config, data_dir: PathBuf, link: RunnerLink) -> Arc<Self> {
        Arc::new(Account {
            config,
            data_dir,
            link,
            mail: OnceCell::new(),
            sign_in: tokio::sync::Mutex::new(None),
            prompt: Mutex::new(None),
        })
    }

    /// Opens the mail with the kept password, or starts signing in through Bridge.
    pub async fn start(&self) -> Result<(), Error> {
        if let Some(password) = self.kept_password().await? {
            return self.open_mail(password);
        }
        let bridge_dir = self.config.bridge.as_deref().ok_or_else(|| {
            Error::Invalid(
                "the keychain holds no IMAP password and there is no Bridge to sign in through"
                    .into(),
            )
        })?;
        let (sign_in, progress) = SignIn::start(bridge_dir).await?;
        *self.sign_in.lock().await = sign_in;
        self.settle(progress).await?;
        self.send_prompt();
        Ok(())
    }

    /// Answers one request from an app. Until the account is signed in, mail requests are
    /// answered `needs_user` and the step is sent again, for an app that started later.
    pub async fn handle(&self, request: &Envelope) -> Result<Value, EnvelopeError> {
        if request.message == LINK {
            let answer = self
                .link(body(request)?)
                .await
                .map_err(|error| error.to_envelope_error())?;
            return Ok(serde_json::to_value(answer).expect("an answer serialises"));
        }
        match self.mail.get() {
            Some(mail) => mail.handle(request).await,
            None => {
                self.send_prompt();
                Err(Error::NeedsUser.to_envelope_error())
            }
        }
    }

    async fn link(&self, request: LinkRequest) -> Result<LinkAnswer, Error> {
        if request.account != self.config.account {
            return Err(Error::NotFound(format!("account {}", request.account)));
        }
        let mut slot = self.sign_in.lock().await;
        if self.mail.get().is_some() {
            return Ok(LinkAnswer { next: None });
        }
        let sign_in = slot
            .as_mut()
            .ok_or_else(|| Error::Invalid("no sign-in is waiting for an answer".into()))?;
        let progress = sign_in.answer(&request.answers).await?;
        let next = self.settle(progress).await?;
        if next.is_none() {
            *slot = None;
        }
        Ok(LinkAnswer { next })
    }

    /// A step becomes the prompt; signing in keeps the password and opens the mail.
    async fn settle(&self, progress: Progress) -> Result<Option<NeedsUser>, Error> {
        match progress {
            Progress::Ask { step, problem } => {
                let prompt = NeedsUser {
                    account: self.config.account.clone(),
                    step,
                    problem,
                };
                *lock(&self.prompt) = Some(prompt.clone());
                Ok(Some(prompt))
            }
            Progress::SignedIn { bridge_password } => {
                // Bridge hands the password out again on the next start while the user stays
                // signed in, so a runner that cannot keep it must not cost the user their mail.
                if let Err(error) = self.keep_password(&bridge_password).await {
                    crate::error::log(&format!("the IMAP password is not kept: {error}"));
                }
                self.open_mail(bridge_password)?;
                *lock(&self.prompt) = None;
                Ok(None)
            }
        }
    }

    fn open_mail(&self, password: String) -> Result<(), Error> {
        let tls = match &self.config.bridge {
            Some(bridge_dir) => Some(bridge::imap_certificate(bridge_dir)?.client_config()),
            None => None,
        };
        // Bridge serves IMAP and SMTP with the one certificate and the one password.
        let sending = Sending {
            login: SmtpLogin {
                host: self.config.host.clone(),
                port: self.config.smtp_port,
                user: self.config.user.clone(),
                password: password.clone(),
                tls: tls.clone(),
            },
            from: self.config.from_address().to_string(),
        };
        let login = ImapLogin {
            host: self.config.host.clone(),
            port: self.config.port,
            user: self.config.user.clone(),
            password,
            tls,
        };
        let service = MailService::open(
            self.config.account.clone(),
            login.clone(),
            ALL_EXTENSIONS,
            &self.data_dir,
        )?
        .with_sending(sending);
        if self.mail.set(Arc::new(service)).is_err() {
            return Ok(());
        }
        tokio::spawn(watch_inbox(
            login,
            inbox_changed_sender(self.link.clone(), self.config.account.clone()),
        ));
        Ok(())
    }

    fn send_prompt(&self) {
        let Some(prompt) = lock(&self.prompt).clone() else {
            return;
        };
        let body = serde_json::to_value(prompt).expect("an event serialises");
        self.link
            .send(Envelope::event(new_id(), EVERY_APP, NEEDS_USER, body));
    }

    async fn kept_password(&self) -> Result<Option<String>, Error> {
        match self
            .link
            .request(RUNNER, SECRET_GET, json!({ "key": PASSWORD_KEY }))
            .await
        {
            Ok(answer) => answer["value"]
                .as_str()
                .map(|value| Some(value.to_string()))
                .ok_or_else(|| {
                    Error::Invalid(format!(
                        "the runner's {SECRET_GET} answer has no string value"
                    ))
                }),
            Err(error) if error.code == ErrorCode::NotFound => Ok(None),
            Err(error) => Err(runner_refused(SECRET_GET, error)),
        }
    }

    async fn keep_password(&self, password: &str) -> Result<(), Error> {
        let body = json!({ "key": PASSWORD_KEY, "value": password });
        self.link
            .request(RUNNER, SECRET_PUT, body)
            .await
            .map(drop)
            .map_err(|error| runner_refused(SECRET_PUT, error))
    }
}

fn inbox_changed_sender(link: RunnerLink, account: String) -> impl Fn() {
    move || {
        let changed = MailChanged {
            account: account.clone(),
            folder: INBOX.into(),
        };
        let body = serde_json::to_value(changed).expect("an event serialises");
        link.send(Envelope::event(new_id(), EVERY_APP, CHANGED, body));
    }
}

pub fn runner_refused(what: &str, error: EnvelopeError) -> Error {
    Error::Invalid(format!("the runner refused {what}: {}", error.message))
}

fn body<T: DeserializeOwned>(request: &Envelope) -> Result<T, EnvelopeError> {
    let body = request.body.clone().unwrap_or_default();
    serde_json::from_value(body).map_err(|_| {
        EnvelopeError::new(
            ErrorCode::Invalid,
            format!(
                "the body of {} does not have the expected shape",
                request.message
            ),
        )
    })
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}
