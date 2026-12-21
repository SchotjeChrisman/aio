//! Signing in to Proton through Bridge's gRPC service (SPEC 8.7). The user's answers go to
//! Login, Login2FA or Login2Passwords; Bridge answers each on its event stream, and that
//! event decides the next step. Once signed in, GetUser gives the password Bridge's IMAP
//! and SMTP take.

use std::collections::BTreeMap;
use std::time::Duration;

use aio_protocol::connector::{CODE_FIELD, LinkStep, LoginField};
use tonic::Streaming;

use crate::bridge::google::protobuf::{BoolValue, Empty, StringValue};
use crate::bridge::proto::{
    EventStreamRequest, LoginErrorType, LoginRequest, StreamEvent, User, UserState, login_event,
    stream_event,
};
use crate::bridge::{self, BridgeClient};
use crate::error::Error;

pub const USERNAME_FIELD: &str = "username";
pub const PASSWORD_FIELD: &str = "password";
pub const MAILBOX_PASSWORD_FIELD: &str = "mailbox_password";
/// Login calls return at once and Bridge talks to Proton before it sends the event.
const EVENT_WAIT: Duration = Duration::from_secs(60);
/// Bridge records the platform of the client that streams its events.
const CLIENT_PLATFORM: &str = "linux";

/// What Bridge waits for from the user.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Awaiting {
    Login,
    Code,
    MailboxPassword,
}

/// What a login event from Bridge means for the sign-in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Ask {
        awaiting: Awaiting,
        problem: Option<String>,
    },
    /// Proton wants a human check in a browser first; the next Login reuses its result.
    Verify {
        url: String,
    },
    SignedIn {
        user_id: String,
    },
}

/// Where a sign-in stands after an answer.
#[derive(Clone, Debug, PartialEq)]
pub enum Progress {
    Ask {
        step: LinkStep,
        problem: Option<String>,
    },
    /// Signed in; the password Bridge's IMAP and SMTP take.
    SignedIn { bridge_password: String },
}

pub struct SignIn {
    client: BridgeClient,
    events: Streaming<StreamEvent>,
    awaiting: Awaiting,
    username: String,
    after_verification: bool,
}

impl SignIn {
    /// Connects, and opens Bridge's event stream when the user has a step to answer; a user
    /// Bridge already has signed in needs none, and then there is no sign-in to keep.
    pub async fn start(bridge_dir: &std::path::Path) -> Result<(Option<SignIn>, Progress), Error> {
        let mut client = bridge::connect(bridge_dir).await?;
        // The user wants no telemetry; updates come with a new image, never from Bridge itself.
        client
            .set_is_telemetry_disabled(BoolValue { value: true })
            .await
            .map_err(call_failed)?;
        client
            .set_is_automatic_update_on(BoolValue { value: false })
            .await
            .map_err(call_failed)?;
        let users = client
            .get_user_list(Empty {})
            .await
            .map_err(call_failed)?
            .into_inner()
            .users;
        if let Some(user) = users
            .into_iter()
            .find(|user| user.state == UserState::Connected as i32)
        {
            let progress = Progress::SignedIn {
                bridge_password: bridge_password(user)?,
            };
            return Ok((None, progress));
        }
        let request = EventStreamRequest {
            client_platform: CLIENT_PLATFORM.into(),
        };
        let events = client
            .run_event_stream(request)
            .await
            .map_err(call_failed)?
            .into_inner();
        let sign_in = SignIn {
            client,
            events,
            awaiting: Awaiting::Login,
            username: String::new(),
            after_verification: false,
        };
        let progress = sign_in.ask(None);
        Ok((Some(sign_in), progress))
    }

    /// Hands the user's answers to the call Bridge waits for and waits for its verdict.
    pub async fn answer(&mut self, answers: &BTreeMap<String, String>) -> Result<Progress, Error> {
        let field = |name: &str| {
            answers
                .get(name)
                .map(String::as_str)
                .filter(|value| !value.is_empty())
        };
        let call = match self.awaiting {
            Awaiting::Login => {
                let (Some(username), Some(password)) =
                    (field(USERNAME_FIELD), field(PASSWORD_FIELD))
                else {
                    return Ok(self.ask(Some("Type your Proton user name and password.".into())));
                };
                self.username = username.into();
                let use_hv_details = self.after_verification.then_some(true);
                self.client
                    .login(login_request(username, password, use_hv_details))
                    .await
            }
            Awaiting::Code => {
                let Some(code) = field(CODE_FIELD) else {
                    return Ok(self.ask(Some("Type the code.".into())));
                };
                self.client
                    .login2_fa(login_request(&self.username, code, None))
                    .await
            }
            Awaiting::MailboxPassword => {
                let Some(password) = field(MAILBOX_PASSWORD_FIELD) else {
                    return Ok(self.ask(Some("Type your mailbox password.".into())));
                };
                self.client
                    .login2_passwords(login_request(&self.username, password, None))
                    .await
            }
        };
        call.map_err(call_failed)?;
        match self.next_outcome().await? {
            Outcome::Ask { awaiting, problem } => {
                self.awaiting = awaiting;
                Ok(self.ask(problem))
            }
            Outcome::Verify { url } => {
                self.awaiting = Awaiting::Login;
                self.after_verification = true;
                let problem = format!(
                    "Proton asks for a human check: open {url} in a browser, then sign in again."
                );
                Ok(self.ask(Some(problem)))
            }
            Outcome::SignedIn { user_id } => {
                let user = self
                    .client
                    .get_user(StringValue { value: user_id })
                    .await
                    .map_err(call_failed)?
                    .into_inner();
                // Bridge quits when its event stream is closed from the client's side, taking
                // it for its GUI going away (service_stream.go); stopping it first does not.
                self.client
                    .stop_event_stream(Empty {})
                    .await
                    .map_err(call_failed)?;
                Ok(Progress::SignedIn {
                    bridge_password: bridge_password(user)?,
                })
            }
        }
    }

    fn ask(&self, problem: Option<String>) -> Progress {
        Progress::Ask {
            step: step_for(self.awaiting),
            problem,
        }
    }

    /// The next login event that settles the call just made; Bridge's other events are skipped.
    async fn next_outcome(&mut self) -> Result<Outcome, Error> {
        let wait = async {
            while let Some(event) = self.events.message().await.map_err(call_failed)? {
                if let Some(stream_event::Event::Login(login)) = event.event
                    && let Some(outcome) = login
                        .event
                        .as_ref()
                        .and_then(|event| outcome_of(event, self.awaiting))
                {
                    return Ok(outcome);
                }
            }
            Err(Error::Bridge("Bridge closed its event stream".into()))
        };
        tokio::time::timeout(EVENT_WAIT, wait)
            .await
            .unwrap_or_else(|_| Err(Error::Timeout))
    }
}

/// What a login event leads to while Bridge waits for `awaiting`; `None` for events that
/// settle nothing (a security key touch, for one).
pub fn outcome_of(event: &login_event::Event, awaiting: Awaiting) -> Option<Outcome> {
    use login_event::Event;
    let ask = |awaiting, problem: Option<&str>| {
        Some(Outcome::Ask {
            awaiting,
            problem: problem.map(Into::into),
        })
    };
    match event {
        Event::Error(error) => {
            let (next, problem) = error_step(error.r#type(), awaiting);
            ask(next, Some(problem))
        }
        Event::TfaRequested(_) | Event::TfaOrFidoRequested(_) => ask(Awaiting::Code, None),
        Event::TwoPasswordRequested(_) => ask(Awaiting::MailboxPassword, None),
        Event::Finished(finished) | Event::AlreadyLoggedIn(finished) => Some(Outcome::SignedIn {
            user_id: finished.user_id.clone(),
        }),
        Event::HvRequested(request) => Some(Outcome::Verify {
            url: request.hv_url.clone(),
        }),
        // A security key cannot be touched through AIO; Proton accepts an authenticator code
        // instead when the account has one.
        Event::FidoRequested(_) => ask(
            Awaiting::Login,
            Some(
                "This account signs in with a security key only. Add an authenticator app in Proton, then try again.",
            ),
        ),
        Event::LoginFidoTouchRequested(_)
        | Event::LoginFidoTouchCompleted(_)
        | Event::LoginFidoPinRequired(_) => None,
    }
}

/// The step after a login error, and what to tell the user.
fn error_step(error: LoginErrorType, awaiting: Awaiting) -> (Awaiting, &'static str) {
    use LoginErrorType::*;
    match error {
        UsernamePasswordError => (Awaiting::Login, "Wrong user name or password."),
        FreeUser => (Awaiting::Login, "Bridge needs a paid Proton plan."),
        ConnectionError => (awaiting, "Bridge cannot reach Proton right now. Try again."),
        TfaError => (Awaiting::Code, "Wrong code. Type the current one."),
        TwoPasswordsError => (Awaiting::MailboxPassword, "Wrong mailbox password."),
        HvError => (
            Awaiting::Login,
            "The human check did not pass. Sign in again.",
        ),
        // Bridge ended the sign-in itself (too many tries, a cancelled step).
        TfaAbort | TwoPasswordsAbort | FidoPinInvalid | FidoPinBlocked | FidoError => {
            (Awaiting::Login, "The sign-in was stopped. Start again.")
        }
    }
}

pub fn step_for(awaiting: Awaiting) -> LinkStep {
    let field = |name: &str, label: &str, secret| LoginField {
        name: name.into(),
        label: label.into(),
        secret,
    };
    match awaiting {
        Awaiting::Login => LinkStep::Login {
            fields: vec![
                field(USERNAME_FIELD, "Proton user name", false),
                field(PASSWORD_FIELD, "Password", true),
            ],
        },
        Awaiting::Code => LinkStep::Code {
            label: "Two-factor code".into(),
        },
        Awaiting::MailboxPassword => LinkStep::Login {
            fields: vec![field(MAILBOX_PASSWORD_FIELD, "Mailbox password", true)],
        },
    }
}

/// Bridge takes every password and code base64-encoded (service_methods.go, base64Decode).
fn login_request(username: &str, secret: &str, use_hv_details: Option<bool>) -> LoginRequest {
    LoginRequest {
        username: username.into(),
        password: base64(secret.as_bytes()).into_bytes(),
        use_hv_details,
    }
}

/// The user's Bridge password is already text (raw base64, user.go BridgePass).
fn bridge_password(user: User) -> Result<String, Error> {
    String::from_utf8(user.password)
        .map_err(|_| Error::Bridge("Bridge gave a password that is not text".into()))
}

fn call_failed(status: tonic::Status) -> Error {
    Error::Bridge(format!("{:?}: {}", status.code(), status.message()))
}

/// Standard base64 with padding, as Go's base64.StdEncoding reads it.
// ponytail: a dozen lines instead of a base64 crate, which is not a dependency.
fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let joined = chunk
            .iter()
            .enumerate()
            .fold(0u32, |joined, (index, byte)| {
                joined | u32::from(*byte) << (16 - 8 * index)
            });
        for position in 0..4 {
            if position <= chunk.len() {
                text.push(ALPHABET[(joined >> (18 - 6 * position) & 0x3f) as usize] as char);
            } else {
                text.push('=');
            }
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bridge::proto::{LoginErrorEvent, LoginFinishedEvent, LoginTfaRequestedEvent};

    #[test]
    fn base64_matches_the_standard_encoding() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
        assert_eq!(base64("pässwörd €".as_bytes()), "cMOkc3N3w7ZyZCDigqw=");
    }

    #[test]
    fn login_events_lead_to_the_next_step() {
        use login_event::Event;
        let tfa = Event::TfaRequested(LoginTfaRequestedEvent {
            username: "someone".into(),
        });
        assert_eq!(
            outcome_of(&tfa, Awaiting::Login),
            Some(Outcome::Ask {
                awaiting: Awaiting::Code,
                problem: None
            })
        );

        let wrong_code = Event::Error(LoginErrorEvent {
            r#type: LoginErrorType::TfaError as i32,
            message: String::new(),
        });
        let Some(Outcome::Ask { awaiting, problem }) = outcome_of(&wrong_code, Awaiting::Code)
        else {
            panic!()
        };
        assert_eq!((awaiting, problem.is_some()), (Awaiting::Code, true));

        let offline = Event::Error(LoginErrorEvent {
            r#type: LoginErrorType::ConnectionError as i32,
            message: String::new(),
        });
        let Some(Outcome::Ask { awaiting, .. }) = outcome_of(&offline, Awaiting::MailboxPassword)
        else {
            panic!()
        };
        assert_eq!(awaiting, Awaiting::MailboxPassword);

        let done = Event::AlreadyLoggedIn(LoginFinishedEvent {
            user_id: "u1".into(),
            was_signed_out: false,
        });
        assert_eq!(
            outcome_of(&done, Awaiting::Login),
            Some(Outcome::SignedIn {
                user_id: "u1".into()
            })
        );
    }
}
