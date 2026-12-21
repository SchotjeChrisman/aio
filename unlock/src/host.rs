//! The one door to the host: every command that touches it (cryptsetup, mount, umount,
//! systemctl, chown, df, ...) runs through `Host`, so tests and the dev run use a stand-in.

use std::io::{self, Write};
use std::process::{Command, Stdio};

#[derive(Debug, Clone, Default)]
pub struct CommandOutput {
    /// `None` when a signal ended the command.
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

impl CommandOutput {
    pub fn succeeded(&self) -> bool {
        self.exit_code == Some(0)
    }
}

pub trait Host: Send + Sync {
    /// Runs `program` with `args`; `stdin`, when given, is written whole and then closed.
    fn run(
        &self,
        program: &str,
        args: &[String],
        stdin: Option<&[u8]>,
    ) -> io::Result<CommandOutput>;
}

/// The real host: programs found on PATH.
pub struct SystemHost;

impl Host for SystemHost {
    fn run(
        &self,
        program: &str,
        args: &[String],
        stdin: Option<&[u8]>,
    ) -> io::Result<CommandOutput> {
        let mut child = Command::new(program)
            .args(args)
            .stdin(if stdin.is_some() {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let mut child_stdin = child.stdin.take();
        // Written from a second thread so a command that prints before reading cannot block.
        let output = std::thread::scope(|scope| {
            let writer = scope.spawn(move || match (child_stdin.as_mut(), stdin) {
                (Some(pipe), Some(bytes)) => pipe.write_all(bytes),
                _ => Ok(()),
            });
            let output = child.wait_with_output();
            writer
                .join()
                .expect("the stdin writer does not panic")
                .and(output)
        })?;
        Ok(CommandOutput {
            exit_code: output.status.code(),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passes_stdin_and_collects_output_and_exit_code() {
        let output = SystemHost
            .run(
                "sh",
                &["-c".into(), "cat; echo oops >&2; exit 3".into()],
                Some(b"no newline"),
            )
            .unwrap();
        assert_eq!(output.stdout, "no newline");
        assert_eq!(output.stderr, "oops\n");
        assert_eq!(output.exit_code, Some(3));
        assert!(SystemHost.run("no-such-program-aio", &[], None).is_err());
    }
}
