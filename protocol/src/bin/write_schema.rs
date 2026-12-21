//! Writes `protocol.schema.json`, from which the client's Dart types are generated.

use aio_protocol::link::{
    ActionMessage, AppsMessage, CloseMessage, HelloMessage, NeedsUserMessage, OpenMessage, PatchMessage,
    ResultMessage, ScreenMessage, WelcomeMessage,
};
use aio_protocol::screen::ScreenDocument;
use schemars::JsonSchema;
use serde_json::Value;

/// Everything the client reads or writes, gathered under one root so every type lands in
/// `$defs` once. Only the schema uses it.
#[allow(dead_code)]
#[derive(JsonSchema)]
struct ClientTypes {
    screen: ScreenDocument,
    hello: HelloMessage,
    open: OpenMessage,
    close: CloseMessage,
    action: ActionMessage,
    welcome: WelcomeMessage,
    apps: AppsMessage,
    screen_message: ScreenMessage,
    patch: PatchMessage,
    result: ResultMessage,
    needs_user: NeedsUserMessage,
}

fn main() {
    let mut schema = schemars::schema_for!(ClientTypes).to_value();
    title_definitions(&mut schema);
    println!("{}", serde_json::to_string_pretty(&schema).expect("a schema always serialises"));
}

/// quicktype names a generated type after its schema's title, else after the first
/// property it meets it in; titling each definition keeps the Rust names in Dart.
fn title_definitions(schema: &mut Value) {
    let Some(definitions) = schema.get_mut("$defs").and_then(Value::as_object_mut) else {
        return;
    };
    for (name, definition) in definitions {
        if let Some(definition) = definition.as_object_mut() {
            definition.insert("title".into(), Value::String(name.clone()));
        }
    }
}
