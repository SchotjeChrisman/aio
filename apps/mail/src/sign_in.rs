//! Signing the account in when the connector needs the user (SPEC 8.6): the step it sends
//! with `needs_user` takes the inbox's place until it is answered. `mail.sign_in` hands
//! the typed answers to the connector's `link`, whose answer is the next step or none.

use std::collections::BTreeMap;

use aio_app::document::{call, document, element};
use aio_app::{Context, Error};
use aio_protocol::catalog::{
    ButtonKind, ButtonProps, ColumnProps, Component, HeaderPlace, HeaderProps, NoticeProps,
    NoticeTone, ScreenProps, TextFieldProps, TextProps, TextSize,
};
use aio_protocol::connector::{
    CODE_FIELD, LINK, LinkAnswer, LinkRequest, LinkStep, LoginField, NeedsUser,
};
use aio_protocol::link::ActionStatus;
use aio_protocol::process::{ActionDeclaration, ActionOutcome, ActionRequest, Clash, Effect};
use aio_protocol::screen::{Bound, Element, ScreenDocument};
use rusqlite::{Connection, OptionalExtension, Transaction};
use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::Mail;

pub const SIGN_IN: &str = "mail.sign_in";
/// Bridge talks to Proton between the answer and its verdict (conn-proton waits 60 s).
const SIGN_IN_TIMEOUT: u32 = 90;
const FORM_GAP: u8 = 14;
/// Where the fields write what is typed, and what the button sends.
const ANSWERS: &str = "/answers";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SignIn {
    answers: BTreeMap<String, String>,
}

pub fn declaration() -> ActionDeclaration {
    ActionDeclaration {
        name: SIGN_IN.into(),
        effect: Effect::Change,
        queueable: false,
        clash: Clash::Apply,
        timeout: SIGN_IN_TIMEOUT,
        params: json!({
            "type": "object",
            "properties": {"answers": {"type": "object", "additionalProperties": {"type": "string"}}},
            "required": ["answers"],
            "additionalProperties": false
        }),
        describe: None,
        // The answers hold the user's Proton password and codes.
        secret: true,
    }
}

/// Keeps the step a `needs_user` event brings, for this app's account.
pub async fn on_needs_user(context: Context, mail: &Mail, event: Value) -> Result<(), Error> {
    let prompt: NeedsUser = serde_json::from_value(event).map_err(|_| {
        Error::Invalid("the needs_user body does not have the expected shape".into())
    })?;
    if prompt.account != mail.config.account {
        return Ok(());
    }
    context
        .write(move |transaction| save_prompt(transaction, &prompt))
        .await
}

pub async fn sign_in(
    context: Context,
    mail: &Mail,
    action: ActionRequest,
) -> Result<ActionOutcome, Error> {
    let params = Value::Object(action.params.into_iter().collect());
    let Ok(SignIn { answers }) = serde_json::from_value(params) else {
        return Ok(outcome(
            ActionStatus::Refused,
            Some("mail.sign_in takes the answers as text".into()),
        ));
    };
    let request = LinkRequest {
        account: mail.config.account.clone(),
        answers,
    };
    let account = mail.config.account.clone();
    match context
        .call::<_, LinkAnswer>(&mail.config.connector, LINK, &request)
        .await
    {
        Ok(LinkAnswer { next: Some(prompt) }) => {
            context
                .write(move |transaction| save_prompt(transaction, &prompt))
                .await?;
            Ok(outcome(ActionStatus::Done, None))
        }
        // Signed in: the connector reports the inbox as changed once it watches it.
        Ok(LinkAnswer { next: None }) => {
            context
                .write(move |transaction| clear_prompt(transaction, &account))
                .await?;
            Ok(outcome(ActionStatus::Done, None))
        }
        Err(Error::Remote(error)) => Ok(outcome(ActionStatus::Failed, Some(error.message))),
        Err(error) => Ok(outcome(ActionStatus::Failed, Some(error.to_string()))),
    }
}

/// The step waiting for the user, if there is one.
pub fn waiting_prompt(connection: &Connection) -> Result<Option<NeedsUser>, Error> {
    let prompt: Option<String> = connection
        .query_row("SELECT prompt FROM sign_in LIMIT 1", [], |row| row.get(0))
        .optional()?;
    prompt
        .map(|prompt| {
            serde_json::from_str(&prompt)
                .map_err(|_| Error::Invalid("a stored sign-in step is unreadable".into()))
        })
        .transpose()
}

fn save_prompt(transaction: &Transaction<'_>, prompt: &NeedsUser) -> Result<(), Error> {
    let stored = serde_json::to_string(prompt).expect("a step serialises");
    transaction.execute(
        "INSERT INTO sign_in (account, prompt) VALUES (?1, ?2)
         ON CONFLICT (account) DO UPDATE SET prompt = excluded.prompt",
        (&prompt.account, stored),
    )?;
    Ok(())
}

fn clear_prompt(transaction: &Transaction<'_>, account: &str) -> Result<(), Error> {
    transaction.execute("DELETE FROM sign_in WHERE account = ?1", [account])?;
    Ok(())
}

/// The sign-in form. Its state starts empty on every drawing, so what was typed leaves the
/// client's copy of the screen once the step moves on.
pub fn sign_in_screen(prompt: &NeedsUser) -> ScreenDocument {
    let mut elements = BTreeMap::new();
    let mut form = element(Component::Column(ColumnProps {
        gap: Some(FORM_GAP),
    }));
    let mut answers = Map::new();

    if let Some(problem) = &prompt.problem {
        elements.insert(
            "problem".to_string(),
            notice(NoticeTone::Error, "Not signed in", problem),
        );
        form.children.push("problem".into());
    }
    let fields: Vec<LoginField> = match &prompt.step {
        LinkStep::Login { fields } => fields.clone(),
        LinkStep::Code { label } => vec![LoginField {
            name: CODE_FIELD.into(),
            label: label.clone(),
            secret: false,
        }],
        LinkStep::Qr { .. } | LinkStep::Unknown => Vec::new(),
    };
    if fields.is_empty() {
        let text = "The mail service asks for a step this version of Mail cannot show.";
        elements.insert(
            "unsupported".to_string(),
            notice(NoticeTone::Warning, "Update Mail", text),
        );
        form.children.push("unsupported".into());
    }
    for field in &fields {
        let id = format!("field_{}", field.name);
        answers.insert(field.name.clone(), Value::String(String::new()));
        elements.insert(id.clone(), text_field(field));
        form.children.push(id);
    }
    if !fields.is_empty() {
        elements.insert("submit".to_string(), submit_button());
        form.children.push("submit".into());
    }

    let intro = element(Component::Text(TextProps {
        text: format!(
            "Mail reaches {} through Proton Mail Bridge, which needs you to sign in.",
            prompt.account
        )
        .into(),
        muted: true,
        size: TextSize::Body,
    }));
    let mut page = element(Component::Screen(ScreenProps {}));
    page.children = vec!["header".into(), "intro".into(), "form".into()];
    elements.insert("header".into(), header());
    elements.insert("intro".into(), intro);
    elements.insert("form".into(), form);
    elements.insert("page".into(), page);
    document("page", json!({ "answers": answers }), elements)
}

fn header() -> Element {
    element(Component::Header(HeaderProps {
        place: HeaderPlace::App,
        trail: vec!["Mail".to_string()].into(),
        title: "Sign in to Proton".to_string().into(),
        note: None,
    }))
}

fn notice(tone: NoticeTone, title: &str, text: &str) -> Element {
    element(Component::Notice(NoticeProps {
        tone,
        title: title.to_string().into(),
        text: text.to_string().into(),
    }))
}

fn text_field(field: &LoginField) -> Element {
    element(Component::TextField(TextFieldProps {
        label: field.label.clone().into(),
        value: Bound::BindState {
            bind_state: format!("{ANSWERS}/{}", field.name),
        },
        placeholder: None,
        help: None,
        error: None,
        disabled: false.into(),
        secret: field.secret.then_some(true),
    }))
}

fn submit_button() -> Element {
    let mut button = element(Component::Button(ButtonProps {
        kind: ButtonKind::Primary,
        label: "Continue".to_string().into(),
        icon: None,
        disabled: false.into(),
    }));
    button.on.insert(
        "press".into(),
        call(SIGN_IN, [("answers", json!({ "$state": ANSWERS }))]),
    );
    button
}

fn outcome(status: ActionStatus, reason: Option<String>) -> ActionOutcome {
    ActionOutcome { status, reason }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_secret_field_is_hidden_and_every_field_starts_empty() {
        let prompt = NeedsUser {
            account: "someone@proton.me".into(),
            step: LinkStep::Login {
                fields: vec![
                    LoginField {
                        name: "username".into(),
                        label: "Proton user name".into(),
                        secret: false,
                    },
                    LoginField {
                        name: "password".into(),
                        label: "Password".into(),
                        secret: true,
                    },
                ],
            },
            problem: Some("Wrong user name or password.".into()),
        };
        let screen = sign_in_screen(&prompt);
        assert_eq!(
            screen.state,
            json!({"answers": {"username": "", "password": ""}})
        );
        let Component::TextField(password) = &screen.elements["field_password"].component else {
            panic!()
        };
        assert_eq!(password.secret, Some(true));
        let Component::TextField(username) = &screen.elements["field_username"].component else {
            panic!()
        };
        assert_eq!(username.secret, None);
        assert!(screen.elements.contains_key("problem"));
    }
}
