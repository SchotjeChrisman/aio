//! One process's life: its socket, its child, its lines, and restarting it after a crash
//! with a delay of 1 s doubling to 60 s (SPEC 5.2).

use std::fs::{self, Permissions};
use std::io::ErrorKind;
use std::os::unix::fs::{PermissionsExt, chown};
use std::path::{Path, PathBuf};
use std::process::{ExitStatus, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use aio_protocol::envelope::Envelope;
use aio_protocol::process::Manifest;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::{UnixListener, UnixStream};
use tokio::process::{Child, Command};
use tokio::sync::{mpsc, watch};

use crate::hub::HubInput;
use crate::json_error_for_log;

/// SPEC 5.1: a line is at most 16 MiB.
pub const MAX_LINE_BYTES: usize = 16 << 20;
/// SPEC 5.1: a process's send queue holds at most 1000 messages.
pub const SEND_QUEUE: usize = 1000;
const FIRST_RESTART_DELAY: Duration = Duration::from_secs(1);
const MAX_RESTART_DELAY: Duration = Duration::from_secs(60);
/// A process that ran this long before it stopped is restarted after the first delay again.
const HEALTHY_RUN: Duration = Duration::from_secs(60);

/// Numbers every start of every process, so the hub can ignore lines from a start that has
/// ended.
static GENERATIONS: AtomicU64 = AtomicU64::new(0);

pub struct ProcessSpec {
    pub name: String,
    pub manifest: Manifest,
    pub folder: PathBuf,
    pub socket: PathBuf,
    /// `AIO_DATA`: its own data folder.
    pub data: PathBuf,
    /// Set when the runner runs as root.
    pub uid: Option<u32>,
    /// The group it runs with, when not its own uid's (a socket folder shared by group).
    pub gid: Option<u32>,
}

enum RunOutcome {
    /// The supervisor stopped it: removed or replaced.
    Stopped,
    Exited(String),
}

pub async fn keep_running(spec: ProcessSpec, mut stop: watch::Receiver<bool>, hub: mpsc::Sender<HubInput>) {
    let mut delay = FIRST_RESTART_DELAY;
    loop {
        let generation = GENERATIONS.fetch_add(1, Ordering::Relaxed) + 1;
        let started = Instant::now();
        let ending = run_once(&spec, generation, &mut stop, &hub).await;
        // The hub only goes away when the runner stops.
        let _ = hub.send(HubInput::ProcessStopped { name: spec.name.clone(), generation }).await;
        let RunOutcome::Exited(why) = ending else { break };
        if started.elapsed() >= HEALTHY_RUN {
            delay = FIRST_RESTART_DELAY;
        }
        eprintln!("aio-runner: {} {why}; starting it again in {} s", spec.name, delay.as_secs());
        tokio::select! {
            () = tokio::time::sleep(delay) => {}
            _ = stop.changed() => break,
        }
        delay = (delay * 2).min(MAX_RESTART_DELAY);
    }
    remove_socket(&spec.socket);
    eprintln!("aio-runner: {} stopped", spec.name);
}

async fn run_once(
    spec: &ProcessSpec,
    generation: u64,
    stop: &mut watch::Receiver<bool>,
    hub: &mpsc::Sender<HubInput>,
) -> RunOutcome {
    let (listener, mut child) = match start(spec) {
        Ok(started) => started,
        Err(error) => return RunOutcome::Exited(format!("could not start: {error}")),
    };
    let stream = tokio::select! {
        accepted = listener.accept() => accepted.map(|(stream, _)| stream),
        status = child.wait() => return RunOutcome::Exited(describe_exit(status)),
        _ = stop.changed() => return kill(child, RunOutcome::Stopped).await,
    };
    drop(listener);
    remove_socket(&spec.socket);
    let stream = match stream {
        Ok(stream) => stream,
        Err(error) => return kill(child, RunOutcome::Exited(format!("could not be accepted: {error}"))).await,
    };
    if let Err(why) = check_peer(&stream, spec.uid) {
        return kill(child, RunOutcome::Exited(why)).await;
    }

    let (reader, writer) = stream.into_split();
    let (outbox, inbox) = mpsc::channel(SEND_QUEUE);
    let connected =
        HubInput::ProcessConnected { name: spec.name.clone(), generation, manifest: spec.manifest.clone(), outbox };
    if hub.send(connected).await.is_err() {
        return kill(child, RunOutcome::Stopped).await;
    }
    let ending = tokio::select! {
        ending = read_lines(&spec.name, generation, reader, hub) => ending,
        ending = write_lines(writer, inbox) => ending,
        status = child.wait() => RunOutcome::Exited(describe_exit(status)),
        _ = stop.changed() => RunOutcome::Stopped,
    };
    kill(child, ending).await
}

/// Binds the process's socket, then starts the process, which connects to it.
fn start(spec: &ProcessSpec) -> std::io::Result<(UnixListener, Child)> {
    remove_socket(&spec.socket);
    let listener = UnixListener::bind(&spec.socket)?;
    fs::set_permissions(&spec.socket, Permissions::from_mode(0o600))?;
    fs::create_dir_all(&spec.data)?;
    if let Some(uid) = spec.uid {
        chown(&spec.socket, Some(uid), Some(uid))?;
        chown(&spec.data, Some(uid), Some(uid))?;
    }
    let mut command = Command::new(program_path(&spec.folder, &spec.manifest.command[0]));
    command
        .args(&spec.manifest.command[1..])
        .current_dir(&spec.folder)
        .env("AIO_SOCKET", &spec.socket)
        .env("AIO_DATA", &spec.data)
        .stdin(Stdio::null())
        .kill_on_drop(true);
    // std drops root's supplementary groups when a uid is set, so the process keeps none.
    if let Some(uid) = spec.uid {
        command.uid(uid).gid(spec.gid.unwrap_or(uid));
    }
    Ok((listener, command.spawn()?))
}

/// A relative command with a slash ("./app-mail") is in the process's folder; a bare name
/// is looked up on PATH.
fn program_path(folder: &Path, program: &str) -> PathBuf {
    if program.contains('/') { folder.join(program) } else { PathBuf::from(program) }
}

/// As root, only the process's own uid may be on the other end of its socket (SPEC 5.1).
fn check_peer(stream: &UnixStream, uid: Option<u32>) -> Result<(), String> {
    let Some(uid) = uid else { return Ok(()) };
    let peer = stream.peer_cred().map_err(|error| format!("has no peer credentials: {error}"))?;
    if peer.uid() != uid {
        return Err(format!("connected as uid {} instead of {uid}", peer.uid()));
    }
    Ok(())
}

async fn read_lines(name: &str, generation: u64, reader: OwnedReadHalf, hub: &mpsc::Sender<HubInput>) -> RunOutcome {
    let mut reader = BufReader::new(reader);
    let mut line = Vec::new();
    loop {
        line.clear();
        let limit = u64::try_from(MAX_LINE_BYTES).expect("16 MiB fits in u64") + 1;
        match (&mut reader).take(limit).read_until(b'\n', &mut line).await {
            Ok(0) => return RunOutcome::Exited("closed its socket".into()),
            Ok(_) => {}
            Err(error) => return RunOutcome::Exited(format!("socket failed: {error}")),
        }
        if line.last() != Some(&b'\n') {
            return RunOutcome::Exited(if line.len() > MAX_LINE_BYTES {
                "sent a line over 16 MiB".into()
            } else {
                "closed its socket mid-line".into()
            });
        }
        let envelope = match serde_json::from_slice::<Envelope>(&line) {
            Ok(envelope) => envelope,
            Err(error) => {
                eprintln!("aio-runner: {name} sent a line that is not an envelope: {}", json_error_for_log(&error));
                continue;
            }
        };
        let input = HubInput::FromProcess { name: name.to_owned(), generation, envelope };
        if hub.send(input).await.is_err() {
            return RunOutcome::Stopped;
        }
    }
}

/// Ends when the hub drops the process's outbox: its queue was full, or the hub found it
/// down.
async fn write_lines(mut writer: OwnedWriteHalf, mut inbox: mpsc::Receiver<Envelope>) -> RunOutcome {
    while let Some(envelope) = inbox.recv().await {
        let mut line = serde_json::to_vec(&envelope).expect("an envelope always serialises");
        line.push(b'\n');
        if let Err(error) = writer.write_all(&line).await {
            return RunOutcome::Exited(format!("socket failed: {error}"));
        }
    }
    RunOutcome::Exited("stopped reading its socket".into())
}

async fn kill(mut child: Child, ending: RunOutcome) -> RunOutcome {
    // It may have exited already; waiting reaps it either way.
    let _ = child.start_kill();
    let _ = child.wait().await;
    ending
}

fn describe_exit(status: std::io::Result<ExitStatus>) -> String {
    match status {
        Ok(status) => format!("exited ({status})"),
        Err(error) => format!("could not be waited on: {error}"),
    }
}

fn remove_socket(socket: &Path) {
    if let Err(error) = fs::remove_file(socket)
        && error.kind() != ErrorKind::NotFound
    {
        eprintln!("aio-runner: cannot remove {}: {error}", socket.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_command_with_a_slash_runs_from_the_process_folder() {
        assert_eq!(program_path(Path::new("/p/app-mail"), "./app-mail"), PathBuf::from("/p/app-mail/./app-mail"));
        assert_eq!(program_path(Path::new("/p/app-mail"), "/usr/bin/env"), PathBuf::from("/usr/bin/env"));
        assert_eq!(program_path(Path::new("/p/app-mail"), "python3"), PathBuf::from("python3"));
    }
}
