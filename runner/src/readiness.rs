//! When the runner is ready (SPEC 5.2): every process started at launch has registered or
//! is marked failed, failed meaning it crashed 3 times before registering or had not
//! registered by the deadline, 30 s after the first starts. The unlock service waits for
//! the `run/ready` file this decides (SPEC 1, 2).

use std::collections::{HashMap, HashSet};
use std::time::Duration;

/// A process that has not registered this long after the first starts is marked failed.
pub const REGISTRATION_DEADLINE: Duration = Duration::from_secs(30);
/// A process that crashed this often before registering is marked failed.
const CRASHES_BEFORE_FAILED: u32 = 3;

/// Events may arrive in any order: a process can register before the supervisor has
/// named the processes it started.
#[derive(Default)]
pub struct Readiness {
    /// The processes started at launch, once the supervisor has named them.
    expected: Option<HashSet<String>>,
    registered: HashSet<String>,
    crashes: HashMap<String, u32>,
    is_past_deadline: bool,
    was_announced: bool,
}

impl Readiness {
    pub fn expect(&mut self, started: impl IntoIterator<Item = String>) {
        self.expected = Some(started.into_iter().collect());
    }

    pub fn registered(&mut self, name: &str) {
        self.registered.insert(name.to_owned());
    }

    /// The process stopped; before it registered, that counts as a crash.
    pub fn stopped(&mut self, name: &str) {
        if !self.registered.contains(name) {
            *self.crashes.entry(name.to_owned()).or_default() += 1;
        }
    }

    /// Its folder was removed, so nothing waits for it any more.
    pub fn removed(&mut self, name: &str) {
        if let Some(expected) = self.expected.as_mut() {
            expected.remove(name);
        }
    }

    pub fn deadline_passed(&mut self) {
        self.is_past_deadline = true;
    }

    /// The failed processes, sorted, the first time every expected process has registered
    /// or failed; None before that and ever after.
    pub fn take_ready(&mut self) -> Option<Vec<String>> {
        if self.was_announced {
            return None;
        }
        let expected = self.expected.as_ref()?;
        let waiting = expected.iter().filter(|name| !self.registered.contains(*name));
        let mut failed = Vec::new();
        for name in waiting {
            if !self.has_failed(name) {
                return None;
            }
            failed.push(name.clone());
        }
        failed.sort();
        self.was_announced = true;
        Some(failed)
    }

    fn has_failed(&self, name: &str) -> bool {
        self.is_past_deadline || self.crashes.get(name).copied().unwrap_or(0) >= CRASHES_BEFORE_FAILED
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expecting(names: &[&str]) -> Readiness {
        let mut readiness = Readiness::default();
        readiness.expect(names.iter().map(|name| name.to_string()));
        readiness
    }

    #[test]
    fn ready_once_every_process_registered() {
        let mut readiness = expecting(&["app-mail", "conn-proton"]);
        readiness.registered("app-mail");
        assert_eq!(readiness.take_ready(), None);
        readiness.registered("conn-proton");
        assert_eq!(readiness.take_ready(), Some(vec![]));
        assert_eq!(readiness.take_ready(), None, "announced once");
    }

    #[test]
    fn nothing_is_ready_before_the_supervisor_names_the_processes() {
        let mut readiness = Readiness::default();
        readiness.registered("app-mail");
        assert_eq!(readiness.take_ready(), None);
        readiness.expect(["app-mail".to_string()]);
        assert_eq!(readiness.take_ready(), Some(vec![]), "registered before it was expected");
    }

    #[test]
    fn three_crashes_before_registering_mark_a_process_failed() {
        let mut readiness = expecting(&["app-mail", "conn-proton"]);
        readiness.registered("app-mail");
        readiness.stopped("app-mail");
        readiness.stopped("conn-proton");
        readiness.stopped("conn-proton");
        assert_eq!(readiness.take_ready(), None);
        readiness.stopped("conn-proton");
        assert_eq!(readiness.take_ready(), Some(vec!["conn-proton".to_string()]));
    }

    #[test]
    fn the_deadline_marks_every_unregistered_process_failed() {
        let mut readiness = expecting(&["app-mail", "conn-b", "conn-a"]);
        readiness.registered("app-mail");
        assert_eq!(readiness.take_ready(), None);
        readiness.deadline_passed();
        assert_eq!(readiness.take_ready(), Some(vec!["conn-a".to_string(), "conn-b".to_string()]));
    }

    #[test]
    fn a_removed_process_is_not_waited_for() {
        let mut readiness = expecting(&["app-mail", "app-gone"]);
        readiness.registered("app-mail");
        readiness.removed("app-gone");
        assert_eq!(readiness.take_ready(), Some(vec![]));
    }

    #[test]
    fn no_processes_is_ready_at_once() {
        assert_eq!(expecting(&[]).take_ready(), Some(vec![]));
    }
}
