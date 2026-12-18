//! The fault the applied-once test injects (SPEC 7.2): only in a build with `test-faults`.

#[cfg(feature = "test-faults")]
const FAULT_VARIABLE: &str = "AIO_FAULT";
#[cfg(feature = "test-faults")]
const AFTER_SEND: &str = "after_send";
#[cfg(feature = "test-faults")]
const FAULT_EXIT_CODE: i32 = 70;

/// Exits when `AIO_FAULT=after_send`: the server has applied the change, its `done` is not
/// written yet.
#[cfg(feature = "test-faults")]
pub fn exit_if_after_send() {
    if std::env::var(FAULT_VARIABLE).as_deref() == Ok(AFTER_SEND) {
        crate::error::log("AIO_FAULT=after_send: exiting before recording done");
        std::process::exit(FAULT_EXIT_CODE);
    }
}

#[cfg(not(feature = "test-faults"))]
pub fn exit_if_after_send() {}
