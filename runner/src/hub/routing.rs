//! Envelopes from processes: to the runner itself, or between processes under the access
//! rules (SPEC 5.2). Anything refused is logged with metadata only, never a body.

use std::collections::HashSet;

use aio_protocol::connector::LINK;
use aio_protocol::envelope::{Envelope, EnvelopeError, EnvelopeKind, ErrorCode, PROTOCOL_VERSION, RUNNER};
use aio_protocol::process::{DEFAULT_ACTION_TIMEOUT, Manifest, ProcessKind, Register};
use serde::Deserialize;
use serde_json::{Value, json};

use super::{Hub, new_id};
use crate::access;
use crate::action_outcome::Ending;
use crate::keychain;

pub const REGISTER: &str = "register";
const SECRET_GET: &str = "secret.get";
const SECRET_PUT: &str = "secret.put";
const SCREEN_UPDATE: &str = "screen.update";

/// A request the runner waits on an answer for, by the process that must answer and the
/// request's id.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PendingKey {
    pub target: String,
    pub id: String,
}

pub enum PendingRequest {
    /// From another process; `request` is kept without its body to address the answer.
    /// For a `link` request, the account it links, to clear its waiting step (SPEC 8.6).
    Process { request: Envelope, link_account: Option<String> },
    ScreenOpen { screen: String },
    Action { action_id: String },
}

/// The part of a `link` request the runner reads; the answers are passed on unread.
#[derive(Deserialize)]
struct LinkAccount {
    account: String,
}

#[derive(Deserialize)]
struct SecretRequest {
    key: String,
}

/// Unknown fields are refused, so a put that names another process fails loudly instead of
/// landing under the sender's own name.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SecretPut {
    key: String,
    value: Value,
}

impl Hub {
    pub(super) fn from_process(&mut self, name: &str, generation: u64, mut envelope: Envelope) {
        let Some(link) = self.processes.get(name).and_then(|entry| entry.link.as_ref()) else {
            return;
        };
        if link.generation != generation {
            return;
        }
        let registered = link.registered;
        envelope.from = name.to_owned();
        if envelope.v != PROTOCOL_VERSION {
            return self.refuse(&envelope, ErrorCode::Invalid, "another protocol major");
        }
        let registering =
            envelope.to == RUNNER && envelope.message == REGISTER && envelope.kind == EnvelopeKind::Request;
        if !registered && !registering {
            return self.refuse(&envelope, ErrorCode::Refused, "register first");
        }
        if envelope.to == RUNNER {
            return self.to_runner(envelope);
        }
        match envelope.kind {
            EnvelopeKind::Request => self.route_request(envelope),
            EnvelopeKind::Response => self.route_response(envelope),
            EnvelopeKind::Event => self.route_event(envelope),
        }
    }

    fn to_runner(&mut self, envelope: Envelope) {
        match (envelope.kind, envelope.message.as_str()) {
            (EnvelopeKind::Request, REGISTER) => self.register(envelope),
            (EnvelopeKind::Request, SECRET_GET) => self.secret_get(envelope),
            (EnvelopeKind::Request, SECRET_PUT) => self.secret_put(envelope),
            (EnvelopeKind::Event, SCREEN_UPDATE) => self.screen_update(envelope),
            (EnvelopeKind::Response, _) => self.runner_response(envelope),
            _ => self.refuse(&envelope, ErrorCode::NotFound, "the runner has no such message"),
        }
    }

    fn register(&mut self, envelope: Envelope) {
        let Some(Ok(registration)) = envelope.body.clone().map(serde_json::from_value::<Register>) else {
            return self.refuse(&envelope, ErrorCode::Invalid, "the body is not a registration");
        };
        let manifest = &self.processes[&envelope.from].manifest;
        if let Err(why) = check_registration(manifest, &registration) {
            return self.refuse(&envelope, ErrorCode::Refused, &why);
        }
        let is_app = registration.app.is_some();
        let entry = self.processes.get_mut(&envelope.from).expect("a process that sent a line is known");
        if let Some(link) = entry.link.as_mut() {
            link.registered = true;
        }
        entry.registration = Some(registration);
        self.respond(&envelope, Ok(json!({})));
        eprintln!("aio-runner: {} registered", envelope.from);
        self.readiness.registered(&envelope.from);
        self.write_ready_if_ready();
        if is_app {
            self.send_apps_if_changed();
            self.ask_for_waiting_screens(&envelope.from);
            self.replay_actions_of(&envelope.from);
        }
    }

    fn secret_get(&mut self, envelope: Envelope) {
        let Some(Ok(request)) = envelope.body.clone().map(serde_json::from_value::<SecretRequest>) else {
            return self.refuse(&envelope, ErrorCode::Invalid, "the body has no key");
        };
        let outcome = match keychain::secret(&self.keychain_file, &envelope.from, &request.key) {
            Ok(Some(value)) => Ok(json!({ "value": value })),
            Ok(None) => Err(EnvelopeError::new(ErrorCode::NotFound, "no such secret")),
            Err(error) => {
                eprintln!("aio-runner: {error}");
                Err(EnvelopeError::new(ErrorCode::Internal, "the keychain cannot be read"))
            }
        };
        self.respond(&envelope, outcome);
    }

    fn secret_put(&mut self, envelope: Envelope) {
        let Some(Ok(put)) = envelope.body.clone().map(serde_json::from_value::<SecretPut>) else {
            return self.refuse(&envelope, ErrorCode::Invalid, "the body is not {key, value}");
        };
        if put.key.is_empty() {
            return self.refuse(&envelope, ErrorCode::Invalid, "the key is empty");
        }
        // ponytail: the hub waits for the fsyncs; puts are rare (a sign-in, a link).
        let outcome = match keychain::put_secret(&self.keychain_file, &envelope.from, &put.key, put.value) {
            Ok(()) => Ok(json!({})),
            Err(error) => {
                eprintln!("aio-runner: {error}");
                Err(EnvelopeError::new(ErrorCode::Internal, "the keychain cannot be written"))
            }
        };
        self.respond(&envelope, outcome);
    }

    fn runner_response(&mut self, envelope: Envelope) {
        let Some(key) = envelope.reply_to.clone().map(|id| PendingKey { target: envelope.from.clone(), id }) else {
            return log_refused(&envelope, "a response without reply_to");
        };
        match self.pending.remove(&key) {
            Some(PendingRequest::ScreenOpen { screen }) => self.screen_answered(&screen, envelope),
            Some(PendingRequest::Action { action_id }) => self.action_answered(&action_id, envelope),
            Some(other) => {
                self.pending.insert(key, other);
                log_refused(&envelope, "answers no request of the runner");
            }
            None => log_refused(&envelope, "answers no open request"),
        }
    }

    fn route_request(&mut self, envelope: Envelope) {
        let allowed = match (self.processes.get(&envelope.from), self.processes.get(&envelope.to)) {
            (Some(caller), Some(callee)) => access::may_call(&caller.manifest, &callee.manifest),
            _ => false,
        };
        if !allowed {
            return self.refuse(&envelope, ErrorCode::Refused, "not allowed");
        }
        if !self.is_up(&envelope.to) {
            let message = format!("{} is not running", envelope.to);
            return self.respond(&envelope, Err(unavailable(message)));
        }
        let key = PendingKey { target: envelope.to.clone(), id: envelope.id.clone() };
        if self.pending.contains_key(&key) {
            return self.refuse(&envelope, ErrorCode::Invalid, "a request with this id is open");
        }
        let link_account = link_account_of(&envelope);
        let request = Envelope { body: None, ..envelope.clone() };
        self.pending.insert(key.clone(), PendingRequest::Process { request, link_account });
        self.expire_after(key, DEFAULT_ACTION_TIMEOUT);
        let target = envelope.to.clone();
        self.deliver(&target, envelope);
    }

    fn route_response(&mut self, envelope: Envelope) {
        let Some(key) = envelope.reply_to.clone().map(|id| PendingKey { target: envelope.from.clone(), id }) else {
            return log_refused(&envelope, "a response without reply_to");
        };
        let answers_open_request = matches!(
            self.pending.get(&key),
            Some(PendingRequest::Process { request, .. }) if request.from == envelope.to
        );
        if !answers_open_request {
            return log_refused(&envelope, "answers no open request");
        }
        let link_account = match self.pending.remove(&key) {
            Some(PendingRequest::Process { link_account, .. }) => link_account,
            _ => None,
        };
        if let Some(account) = link_account {
            self.link_answered(&envelope.from, &account, &envelope);
        }
        let requester = envelope.to.clone();
        self.deliver(&requester, envelope);
    }

    fn route_event(&mut self, envelope: Envelope) {
        let sender = self.processes[&envelope.from].manifest.clone();
        if envelope.to.is_empty() {
            return self.broadcast_event(&sender, envelope);
        }
        let allowed = self
            .processes
            .get(&envelope.to)
            .is_some_and(|receiver| access::may_send_event(&sender, &receiver.manifest));
        if !allowed {
            return log_refused(&envelope, "not allowed");
        }
        if !self.is_up(&envelope.to) {
            return log_refused(&envelope, "the receiver is not running");
        }
        let receiver = envelope.to.clone();
        self.deliver(&receiver, envelope.clone());
        if sender.kind == ProcessKind::Connector {
            self.connector_event_sent(&envelope, vec![receiver]);
        }
    }

    /// A connector's event with `to` empty goes to every app it serves.
    fn broadcast_event(&mut self, sender: &Manifest, envelope: Envelope) {
        if sender.kind != ProcessKind::Connector {
            return log_refused(&envelope, "only a connector may send to every app");
        }
        let receivers: Vec<String> = self
            .processes
            .iter()
            .filter(|(name, entry)| access::serves(sender, &entry.manifest) && self.is_up(name))
            .map(|(name, _)| name.clone())
            .collect();
        for receiver in &receivers {
            self.deliver(receiver, envelope.clone());
        }
        self.connector_event_sent(&envelope, receivers);
    }

    pub(super) fn request_expired(&mut self, key: PendingKey) {
        let Some(pending) = self.pending.remove(&key) else {
            return;
        };
        match pending {
            PendingRequest::Process { request, .. } => {
                log_refused(&request, "timed out");
                let message = format!("{} did not answer in time", key.target);
                self.respond(&request, Err(EnvelopeError::new(ErrorCode::Timeout, message)));
            }
            PendingRequest::ScreenOpen { screen } => {
                eprintln!("aio-runner: {} did not answer screen.open in time", key.target);
                self.screens.ask_failed(&screen);
            }
            PendingRequest::Action { action_id } => self.settle_action(&action_id, Ending::TimedOut),
        }
    }

    /// Answers the requests a stopped process was answering, and forgets those it sent.
    pub(super) fn fail_requests_of(&mut self, name: &str) {
        let lost: Vec<(PendingKey, PendingRequest)> = self.pending.extract_if(|key, _| key.target == name).collect();
        self.pending
            .retain(|_, pending| !matches!(pending, PendingRequest::Process { request, .. } if request.from == name));
        if self.processes.get(name).is_some_and(|entry| entry.manifest.kind == ProcessKind::Connector) {
            let waiting_apps: HashSet<String> = lost
                .iter()
                .filter_map(|(_, pending)| match pending {
                    PendingRequest::Process { request, .. } => Some(request.from.clone()),
                    _ => None,
                })
                .collect();
            self.actions.connector_crashed_under(&waiting_apps);
        }
        for (_, pending) in lost {
            match pending {
                PendingRequest::Process { request, .. } => {
                    self.respond(&request, Err(unavailable(format!("{name} stopped before answering"))))
                }
                PendingRequest::ScreenOpen { screen } => self.screens.ask_failed(&screen),
                PendingRequest::Action { action_id } => self.settle_action(&action_id, Ending::AppStopped),
            }
        }
    }

    /// Logs a refused envelope and, for a request, answers it with `code`.
    pub(super) fn refuse(&mut self, envelope: &Envelope, code: ErrorCode, why: &str) {
        log_refused(envelope, why);
        if envelope.kind == EnvelopeKind::Request {
            self.respond(envelope, Err(EnvelopeError::new(code, why)));
        }
    }

    /// Answers `request` in the runner's name.
    pub(super) fn respond(&mut self, request: &Envelope, outcome: Result<Value, EnvelopeError>) {
        let mut response = Envelope::response(new_id(), request, outcome);
        response.from = RUNNER.into();
        self.deliver(&request.from, response);
    }
}

fn check_registration(manifest: &Manifest, registration: &Register) -> Result<(), String> {
    if registration.name != manifest.name {
        return Err(format!("it registered as {}", registration.name));
    }
    if registration.protocol != PROTOCOL_VERSION {
        return Err(format!("it speaks protocol {}", registration.protocol));
    }
    match manifest.kind {
        ProcessKind::App if registration.app.is_none() => Err("an app must register its app part".into()),
        ProcessKind::Connector if registration.connector.is_none() => {
            Err("a connector must register its connector part".into())
        }
        _ => Ok(()),
    }
}

/// The account of a `link` request; None for any other request.
fn link_account_of(request: &Envelope) -> Option<String> {
    if request.message != LINK {
        return None;
    }
    let body = request.body.clone()?;
    serde_json::from_value::<LinkAccount>(body).ok().map(|link| link.account)
}

fn unavailable(message: String) -> EnvelopeError {
    EnvelopeError { code: ErrorCode::Unavailable, message, retry: true }
}

fn log_refused(envelope: &Envelope, why: &str) {
    eprintln!(
        "aio-runner: refused {:?} {} id={} from={} to={}: {why}",
        envelope.kind, envelope.message, envelope.id, envelope.from, envelope.to
    );
}
