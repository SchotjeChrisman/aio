//! What an app supplies: its registration, migrations, one function per screen route,
//! its action handlers, the events it listens to and its background work.

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use aio_protocol::process::{ActionDeclaration, ActionOutcome, ActionRequest, AppRegistration};
use aio_protocol::screen::ScreenDocument;
use rusqlite::Connection;
use serde_json::Value;

use crate::routes::{RouteParams, RoutePattern};
use crate::{Context, Error};

pub(crate) type BoxFuture<T> = Pin<Box<dyn Future<Output = T> + Send>>;
pub(crate) type ScreenFunction =
    Arc<dyn Fn(&Connection, &RouteParams) -> Result<ScreenDocument, Error> + Send + Sync>;
pub(crate) type ActionHandler =
    Arc<dyn Fn(Context, ActionRequest) -> BoxFuture<Result<ActionOutcome, Error>> + Send + Sync>;
pub(crate) type EventHandler = Arc<dyn Fn(Context, Value) -> BoxFuture<Result<(), Error>> + Send + Sync>;
pub(crate) type Task = Arc<dyn Fn(Context) -> BoxFuture<Result<(), Error>> + Send + Sync>;

pub struct App {
    pub(crate) name: String,
    pub(crate) version: String,
    pub(crate) registration: AppRegistration,
    pub(crate) migrations: Vec<&'static str>,
    pub(crate) screens: Vec<(RoutePattern, ScreenFunction)>,
    pub(crate) actions: HashMap<String, ActionHandler>,
    pub(crate) events: HashMap<String, EventHandler>,
    pub(crate) start_tasks: Vec<Task>,
    pub(crate) repeating_tasks: Vec<(Duration, Task)>,
}

impl App {
    /// `name` is the process name ("app-mail"); `registration.actions` fills from
    /// [`App::action`].
    pub fn new(name: &str, version: &str, registration: AppRegistration) -> Self {
        Self {
            name: name.to_string(),
            version: version.to_string(),
            registration,
            migrations: Vec::new(),
            screens: Vec::new(),
            actions: HashMap::new(),
            events: HashMap::new(),
            start_tasks: Vec::new(),
            repeating_tasks: Vec::new(),
        }
    }

    /// Numbered forward-only migrations: the first takes the schema from version 0 to 1.
    pub fn migrations(mut self, migrations: &[&'static str]) -> Self {
        self.migrations = migrations.to_vec();
        self
    }

    /// A screen route after the app's prefix, such as `inbox` or `thread/{id}`.
    pub fn screen<F>(mut self, pattern: &str, render: F) -> Self
    where
        F: Fn(&Connection, &RouteParams) -> Result<ScreenDocument, Error> + Send + Sync + 'static,
    {
        self.screens.push((RoutePattern::parse(pattern), Arc::new(render)));
        self
    }

    /// Declares an action and handles it. An `Err` answers the action `failed`.
    pub fn action<F, Fut>(mut self, declaration: ActionDeclaration, handle: F) -> Self
    where
        F: Fn(Context, ActionRequest) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<ActionOutcome, Error>> + Send + 'static,
    {
        let name = declaration.name.clone();
        self.registration.actions.push(declaration);
        self.actions.insert(name, Arc::new(move |context, request| Box::pin(handle(context, request))));
        self
    }

    /// Handles every event of `message` type, such as `mail.changed`, with its body.
    pub fn on_event<F, Fut>(mut self, message: &str, handle: F) -> Self
    where
        F: Fn(Context, Value) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<(), Error>> + Send + 'static,
    {
        self.events.insert(message.to_string(), Arc::new(move |context, body| Box::pin(handle(context, body))));
        self
    }

    /// Runs once after the runner accepted the registration.
    pub fn on_start<F, Fut>(mut self, task: F) -> Self
    where
        F: Fn(Context) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<(), Error>> + Send + 'static,
    {
        self.start_tasks.push(Arc::new(move |context| Box::pin(task(context))));
        self
    }

    /// Runs every `period`, the first time one period after the start.
    pub fn every<F, Fut>(mut self, period: Duration, task: F) -> Self
    where
        F: Fn(Context) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<(), Error>> + Send + 'static,
    {
        self.repeating_tasks.push((period, Arc::new(move |context| Box::pin(task(context)))));
        self
    }

    /// The first part of the app's screen ids: the process name without `app-`.
    pub fn screen_prefix(&self) -> &str {
        self.name.strip_prefix("app-").unwrap_or(&self.name)
    }

    pub(crate) fn find_screen(&self, screen: &str) -> Option<(ScreenFunction, RouteParams)> {
        let route = screen.strip_prefix(self.screen_prefix())?.strip_prefix('/')?;
        self.screens
            .iter()
            .find_map(|(pattern, render)| pattern.matches(route).map(|params| (render.clone(), params)))
    }
}
