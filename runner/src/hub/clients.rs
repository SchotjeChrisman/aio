//! Client connections: hello, opening and closing screens, and screen documents from apps
//! on their way to the clients that have them open (SPEC 4).

use aio_protocol::envelope::{Envelope, PROTOCOL_VERSION, RUNNER};
use aio_protocol::link::{AppsMessage, ClientMessage, HelloMessage, RunnerMessage, WelcomeMessage};
use aio_protocol::process::{DEFAULT_ACTION_TIMEOUT, ScreenRef, ScreenUpdate};
use aio_protocol::screen::ScreenDocument;
use serde_json::json;
use tokio::sync::mpsc::error::TrySendError;

use super::routing::{PendingKey, PendingRequest};
use super::{Hub, new_id};
use crate::client_link::ConnectionId;
use crate::screens::{OpenStep, app_of};

const SCREEN_OPEN: &str = "screen.open";
const SCREEN_CLOSE: &str = "screen.close";

impl Hub {
    pub(super) fn from_client(&mut self, connection: ConnectionId, message: ClientMessage) {
        let Some(client) = self.clients.get(&connection) else {
            return;
        };
        match message {
            ClientMessage::Hello(hello) => self.hello(connection, hello),
            _ if !client.greeted => {
                eprintln!("aio-runner: connection {connection} spoke before hello; closing it");
                self.drop_client(connection);
            }
            ClientMessage::Open(open) => self.open_screen(connection, open.screen),
            ClientMessage::Close(close) => self.close_screen(connection, &close.screen),
            ClientMessage::Action(action) => self.receive_action(connection, action),
        }
    }

    // ponytail: every client counts as catalog 1. The Rule 9 filter (SPEC 5.4: replace
    // elements a client's catalog lacks, send it full screens only) goes where screens and
    // patches are sent to a connection, once a second catalog exists.
    fn hello(&mut self, connection: ConnectionId, hello: HelloMessage) {
        let refused = hello.protocol != PROTOCOL_VERSION;
        let welcome = WelcomeMessage { runner_version: env!("CARGO_PKG_VERSION").into(), protocol: PROTOCOL_VERSION, refused };
        self.send_to_client(connection, RunnerMessage::Welcome(welcome));
        if refused {
            eprintln!("aio-runner: connection {connection} speaks protocol {}; refused", hello.protocol);
            return self.drop_client(connection);
        }
        let Some(client) = self.clients.get_mut(&connection) else {
            return;
        };
        client.greeted = true;
        let apps = self.app_entries();
        self.send_to_client(connection, RunnerMessage::Apps(AppsMessage { apps }));
    }

    fn open_screen(&mut self, connection: ConnectionId, screen: String) {
        match self.screens.open(&screen, connection) {
            OpenStep::Send(message) => self.send_to_client(connection, message),
            OpenStep::Wait => {}
            OpenStep::AskApp => self.ask_for_screen(screen),
        }
    }

    /// An app that is down is asked when it registers again.
    fn ask_for_screen(&mut self, screen: String) {
        let app = app_of(&screen);
        if !self.is_up(&app) {
            if !self.processes.contains_key(&app) {
                eprintln!("aio-runner: no app {app} for screen {screen}");
            }
            return self.screens.ask_failed(&screen);
        }
        self.request_screen(&app, screen);
    }

    pub(super) fn ask_for_waiting_screens(&mut self, app: &str) {
        for screen in self.screens.take_unasked_of(app) {
            self.request_screen(app, screen);
        }
    }

    fn request_screen(&mut self, app: &str, screen: String) {
        let mut request = Envelope::request(new_id(), app, SCREEN_OPEN, json!(ScreenRef { screen: screen.clone() }));
        request.from = RUNNER.into();
        let key = PendingKey { target: app.to_owned(), id: request.id.clone() };
        self.pending.insert(key.clone(), PendingRequest::ScreenOpen { screen });
        self.expire_after(key, DEFAULT_ACTION_TIMEOUT);
        self.deliver(app, request);
    }

    pub(super) fn screen_answered(&mut self, screen: &str, response: Envelope) {
        if let Some(error) = &response.error {
            eprintln!("aio-runner: {} could not open {screen}: {:?}", response.from, error.code);
            return self.screens.ask_failed(screen);
        }
        match response.body.map(serde_json::from_value::<ScreenDocument>) {
            Some(Ok(document)) if document.screen == screen => self.send_document(document),
            _ => {
                eprintln!("aio-runner: {} answered screen.open for {screen} without its document", response.from);
                self.screens.ask_failed(screen);
            }
        }
    }

    pub(super) fn screen_update(&mut self, event: Envelope) {
        let from = event.from.clone();
        match event.body.map(serde_json::from_value::<ScreenUpdate>) {
            Some(Ok(update)) if app_of(&update.screen) == from && update.document.screen == update.screen => {
                self.send_document(update.document)
            }
            Some(Ok(update)) => eprintln!("aio-runner: refused screen.update from {from} for {}", update.screen),
            _ => eprintln!("aio-runner: refused screen.update from {from}: not a screen update"),
        }
    }

    fn send_document(&mut self, document: ScreenDocument) {
        for (connection, message) in self.screens.accept(document) {
            self.send_to_client(connection, message);
        }
    }

    fn close_screen(&mut self, connection: ConnectionId, screen: &str) {
        if self.screens.close(screen, connection) {
            self.tell_app_closed(screen);
        }
    }

    fn tell_app_closed(&mut self, screen: &str) {
        let app = app_of(screen);
        if !self.is_up(&app) {
            return;
        }
        let mut event = Envelope::event(new_id(), &app, SCREEN_CLOSE, json!(ScreenRef { screen: screen.to_owned() }));
        event.from = RUNNER.into();
        self.deliver(&app, event);
    }

    /// Dropping the connection's outbox makes its task close the socket.
    pub(super) fn drop_client(&mut self, connection: ConnectionId) {
        if self.clients.remove(&connection).is_none() {
            return;
        }
        for screen in self.screens.close_all(connection) {
            self.tell_app_closed(&screen);
        }
    }

    /// A client more than 1000 messages behind is disconnected and gets full screens when
    /// it comes back (SPEC 4).
    pub(super) fn send_to_client(&mut self, connection: ConnectionId, message: RunnerMessage) {
        let Some(client) = self.clients.get(&connection) else {
            return;
        };
        match client.outbox.try_send(message) {
            Ok(()) => {}
            Err(TrySendError::Full(_)) => {
                eprintln!("aio-runner: connection {connection} fell behind; closing it");
                self.drop_client(connection);
            }
            Err(TrySendError::Closed(_)) => self.drop_client(connection),
        }
    }
}
