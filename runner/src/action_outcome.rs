//! How the end of a forwarded action becomes the status a client gets (SPEC 7.2): a change
//! whose fate the runner cannot know is `unknown`, never `failed`, so the user checks before
//! sending again.

use aio_protocol::envelope::{EnvelopeError, ErrorCode};
use aio_protocol::link::ActionStatus;
use aio_protocol::process::{ActionOutcome, Effect};

#[derive(Debug, PartialEq)]
pub enum Ending {
    Answered(ActionOutcome),
    Error(EnvelopeError),
    /// The app's answer did not parse.
    Malformed,
    /// The app stopped before answering.
    AppStopped,
    TimedOut,
}

/// `connector_crashed`: a connector the app was waiting on stopped while the action ran.
pub fn settle(effect: Effect, ending: Ending, connector_crashed: bool) -> (ActionStatus, Option<String>) {
    let unsure = |reason: &str| match effect {
        Effect::Change => (ActionStatus::Unknown, Some(reason.to_owned())),
        Effect::Read => (ActionStatus::Failed, Some(reason.to_owned())),
    };
    match ending {
        Ending::Answered(outcome) if outcome.status == ActionStatus::Failed && connector_crashed => {
            unsure("a connector stopped while it ran")
        }
        Ending::Answered(outcome) => (outcome.status, outcome.reason),
        Ending::Error(error) => match error.code {
            ErrorCode::Refused | ErrorCode::Invalid | ErrorCode::NotFound | ErrorCode::NeedsChris => {
                (ActionStatus::Refused, Some(error.message))
            }
            ErrorCode::Unavailable | ErrorCode::Timeout | ErrorCode::Internal => unsure(&error.message),
        },
        Ending::Malformed => unsure("the app's answer was not readable"),
        Ending::AppStopped => unsure("the app stopped while it ran"),
        Ending::TimedOut => unsure("it timed out"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answered(status: ActionStatus) -> Ending {
        Ending::Answered(ActionOutcome { status, reason: None })
    }

    #[test]
    fn an_answer_stands_as_given() {
        assert_eq!(settle(Effect::Change, answered(ActionStatus::Done), false), (ActionStatus::Done, None));
        assert_eq!(settle(Effect::Change, answered(ActionStatus::Done), true).0, ActionStatus::Done);
        assert_eq!(settle(Effect::Change, answered(ActionStatus::Failed), false).0, ActionStatus::Failed);
    }

    #[test]
    fn a_change_that_may_have_happened_is_unknown() {
        for ending in [Ending::TimedOut, Ending::AppStopped, Ending::Malformed] {
            assert_eq!(settle(Effect::Change, ending, false).0, ActionStatus::Unknown);
        }
        assert_eq!(settle(Effect::Change, answered(ActionStatus::Failed), true).0, ActionStatus::Unknown);
        let internal = Ending::Error(EnvelopeError::new(ErrorCode::Internal, "boom"));
        assert_eq!(settle(Effect::Change, internal, false).0, ActionStatus::Unknown);
    }

    #[test]
    fn a_read_that_did_not_finish_failed() {
        assert_eq!(settle(Effect::Read, Ending::TimedOut, false).0, ActionStatus::Failed);
        assert_eq!(settle(Effect::Read, answered(ActionStatus::Failed), true).0, ActionStatus::Failed);
    }

    #[test]
    fn a_refusal_is_a_refusal() {
        let refused = Ending::Error(EnvelopeError::new(ErrorCode::Invalid, "bad params"));
        assert_eq!(settle(Effect::Change, refused, false), (ActionStatus::Refused, Some("bad params".into())));
    }
}
