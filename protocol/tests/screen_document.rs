use aio_protocol::catalog::{ButtonKind, Component, HeaderPlace};
use aio_protocol::screen::{Bound, ScreenDocument};
use serde_json::json;

fn thread_screen() -> serde_json::Value {
    json!({
        "screen": "mail/thread/42", "version": 7, "catalog": 1, "root": "page",
        "state": {"thread": {"id": 42, "subject": "Dinner on Friday?"}, "reply": {"text": ""}},
        "elements": {
            "page": {"type": "Screen", "props": {}, "children": ["header", "send"]},
            "header": {"type": "Header", "props": {"place": "Deep", "trail": ["Mail", "Inbox"],
                                                   "title": {"$state": "/thread/subject"}}},
            "send": {"type": "Button", "props": {"kind": "Primary", "label": "Send", "icon": "send"},
                     "on": {"press": {"action": "mail.send",
                                      "params": {"reply_to": {"$state": "/thread/id"}}}}}
        }
    })
}

#[test]
fn a_screen_document_reads_into_typed_props() {
    let document: ScreenDocument = serde_json::from_value(thread_screen()).unwrap();

    let Component::Header(header) = &document.elements["header"].component else {
        panic!("header is not a Header");
    };
    assert_eq!(header.place, HeaderPlace::Deep);
    assert_eq!(header.title, Bound::State { state: "/thread/subject".into() });

    let send = &document.elements["send"];
    let Component::Button(button) = &send.component else {
        panic!("send is not a Button");
    };
    assert_eq!(button.kind, ButtonKind::Primary);
    assert_eq!(button.disabled, Bound::Value(false));
    assert_eq!(send.on["press"].action, "mail.send");
}

#[test]
fn a_screen_document_writes_back_unchanged() {
    let document: ScreenDocument = serde_json::from_value(thread_screen()).unwrap();
    let written = serde_json::to_value(&document).unwrap();
    let read_again: ScreenDocument = serde_json::from_value(written).unwrap();
    assert_eq!(read_again, document);
}

#[test]
fn an_element_type_outside_the_catalog_is_refused() {
    let mut screen = thread_screen();
    screen["elements"]["send"]["type"] = json!("Carousel");
    assert!(serde_json::from_value::<ScreenDocument>(screen).is_err());
}

#[test]
fn a_prop_of_the_wrong_type_is_refused() {
    let mut screen = thread_screen();
    screen["elements"]["send"]["props"]["kind"] = json!("Loud");
    assert!(serde_json::from_value::<ScreenDocument>(screen).is_err());
}

#[test]
fn link_messages_carry_their_type_tag() {
    use aio_protocol::link::{ClientMessage, RunnerMessage};
    let open: ClientMessage = serde_json::from_value(json!({"type": "open", "screen": "mail/inbox"})).unwrap();
    assert_eq!(serde_json::to_value(&open).unwrap(), json!({"type": "open", "screen": "mail/inbox"}));
    let screen: RunnerMessage = serde_json::from_value(json!({"type": "screen", "document": thread_screen()})).unwrap();
    assert!(matches!(screen, RunnerMessage::Screen(_)));
}

#[test]
fn a_response_goes_back_to_the_sender() {
    use aio_protocol::envelope::{Envelope, EnvelopeKind};
    let mut request = Envelope::request("1".into(), "conn-proton", "mail.sync", json!({}));
    request.from = "app-mail".into();
    let response = Envelope::response("2".into(), &request, Ok(json!({"cursor": "c"})));
    assert_eq!((response.kind, response.to.as_str(), response.reply_to.as_deref()),
               (EnvelopeKind::Response, "app-mail", Some("1")));
}
