//! The command line: which command runs, the paths it uses (SPEC 1, with SPEC's paths as
//! defaults so tests and a dev run can use temporary folders) and the service's limits.

use std::net::IpAddr;
use std::path::PathBuf;
use std::time::Duration;

pub const USAGE: &str = "usage:
  aio-unlock serve --listen <ip> [--port 7443] [--pair-port 7444] [--units a.service,b.service] [paths]
  aio-unlock setup [--size 200G] [paths]
  aio-unlock pair-code [paths]
  aio-unlock recover [paths]
  aio-unlock grow <size> [paths]
  aio-unlock install <folder> [paths]
paths: [--state-dir /var/lib/aio-unlock] [--shared-dir /var/lib/aio-unlock/shared]
       [--run-dir /run/aio-unlock] [--image /srv/aio/volume.img] [--data /srv/aio/data]";

const DEFAULT_PORT: u16 = 7443;
const DEFAULT_PAIR_PORT: u16 = 7444;
const DEFAULT_IMAGE_SIZE: &str = "200G";
/// SPEC 2's start order: Radicale, Bridge, signal-cli, then AIO.
const DEFAULT_UNITS: [&str; 4] = [
    "aio-radicale.service",
    "aio-bridge.service",
    "aio-signal-cli.service",
    "aio.service",
];

/// Where everything lives. Only `data` is on the encrypted volume.
#[derive(Debug, Clone, PartialEq)]
pub struct Paths {
    /// attempts.json and server.key.
    pub state_dir: PathBuf,
    /// devices.json, failed.json and server.crt; read-only inside the AIO container.
    pub shared_dir: PathBuf,
    /// In memory (tmpfs): a first-device code waiting for the service, so a code never
    /// reaches the host disk (Rule 1, the user's "codes stay out too").
    pub run_dir: PathBuf,
    pub image: PathBuf,
    /// The volume's mount point.
    pub data: PathBuf,
}

impl Default for Paths {
    fn default() -> Self {
        Self {
            state_dir: PathBuf::from("/var/lib/aio-unlock"),
            shared_dir: PathBuf::from("/var/lib/aio-unlock/shared"),
            run_dir: PathBuf::from("/run/aio-unlock"),
            image: PathBuf::from("/srv/aio/volume.img"),
            data: PathBuf::from("/srv/aio/data"),
        }
    }
}

impl Paths {
    pub fn attempts_file(&self) -> PathBuf {
        self.state_dir.join("attempts.json")
    }

    pub fn server_key_file(&self) -> PathBuf {
        self.state_dir.join("server.key")
    }

    /// A code made on the console, waiting for the service to take it over.
    pub fn first_device_code_file(&self) -> PathBuf {
        self.run_dir.join("first-device-code.json")
    }

    pub fn devices_file(&self) -> PathBuf {
        self.shared_dir.join("devices.json")
    }

    pub fn failed_file(&self) -> PathBuf {
        self.shared_dir.join("failed.json")
    }

    pub fn server_certificate_file(&self) -> PathBuf {
        self.shared_dir.join("server.crt")
    }

    /// The AIO container's folder on the volume.
    pub fn aio_dir(&self) -> PathBuf {
        self.data.join("aio")
    }

    /// One folder per process (SPEC 5.2), with `.staging/` for installs.
    pub fn processes_dir(&self) -> PathBuf {
        self.aio_dir().join("processes")
    }

    pub fn runner_dir(&self) -> PathBuf {
        self.aio_dir().join("runner")
    }

    pub fn runner_server_key_file(&self) -> PathBuf {
        self.runner_dir().join("server.key")
    }

    pub fn run_dir(&self) -> PathBuf {
        self.aio_dir().join("run")
    }

    pub fn ready_file(&self) -> PathBuf {
        self.run_dir().join("ready")
    }

    pub fn moved_failed_file(&self) -> PathBuf {
        self.run_dir().join("failed.json")
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ServeSettings {
    pub paths: Paths,
    /// The NetBird address; bound even before the interface has it (IP_FREEBIND).
    pub listen: IpAddr,
    pub port: u16,
    pub pair_port: u16,
    pub units: Vec<String>,
}

/// SPEC 2 and 3's numbers. Tests shorten them; the binary always uses the defaults.
#[derive(Debug, Clone)]
pub struct Limits {
    /// TLS handshake and request headers, each.
    pub header_timeout: Duration,
    pub idle_timeout: Duration,
    pub max_body_bytes: usize,
    pub max_connections: usize,
    pub first_device_code_lifetime: Duration,
    pub later_device_code_lifetime: Duration,
    pub ready_wait: Duration,
    /// How long `GET /v1/pair-code/<code>` holds an unchanged answer (spec choice).
    pub long_poll: Duration,
    /// How often codes are expired and a console-made code is picked up.
    pub tick: Duration,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            header_timeout: Duration::from_secs(10),
            idle_timeout: Duration::from_secs(60),
            max_body_bytes: 4096,
            max_connections: 8,
            first_device_code_lifetime: Duration::from_secs(10 * 60),
            later_device_code_lifetime: Duration::from_secs(5 * 60),
            ready_wait: Duration::from_secs(120),
            long_poll: Duration::from_secs(25),
            tick: Duration::from_millis(250),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Command {
    Serve(ServeSettings),
    Setup { paths: Paths, image_bytes: u64 },
    PairCode(Paths),
    Recover(Paths),
    Grow { paths: Paths, image_bytes: u64 },
    Install { paths: Paths, folder: PathBuf },
}

pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Command, String> {
    let mut args = args.into_iter();
    let command = args.next().ok_or("no command given")?;
    let mut positional = Vec::new();
    let mut paths = Paths::default();
    let (mut listen, mut port, mut pair_port, mut units, mut size) =
        (None, DEFAULT_PORT, DEFAULT_PAIR_PORT, None, None);
    while let Some(argument) = args.next() {
        if !argument.starts_with("--") {
            positional.push(argument);
            continue;
        }
        let value = args
            .next()
            .ok_or_else(|| format!("{argument} needs a value"))?;
        match argument.as_str() {
            "--state-dir" => paths.state_dir = PathBuf::from(value),
            "--shared-dir" => paths.shared_dir = PathBuf::from(value),
            "--run-dir" => paths.run_dir = PathBuf::from(value),
            "--image" => paths.image = PathBuf::from(value),
            "--data" => paths.data = PathBuf::from(value),
            "--listen" if command == "serve" => {
                listen = Some(
                    value
                        .parse()
                        .map_err(|_| format!("--listen {value} is not an IP address"))?,
                )
            }
            "--port" if command == "serve" => port = parse_port(&value)?,
            "--pair-port" if command == "serve" => pair_port = parse_port(&value)?,
            "--units" if command == "serve" => {
                units = Some(value.split(',').map(String::from).collect())
            }
            "--size" if command == "setup" => size = Some(value),
            other => return Err(format!("unknown argument {other} for {command}")),
        }
    }
    let expected_positional = usize::from(command == "grow" || command == "install");
    if positional.len() != expected_positional {
        return Err(format!(
            "{command} takes {expected_positional} plain argument(s), got {positional:?}"
        ));
    }
    match command.as_str() {
        "serve" => Ok(Command::Serve(ServeSettings {
            paths,
            listen: listen.ok_or("--listen is required")?,
            port,
            pair_port,
            units: units.unwrap_or_else(|| DEFAULT_UNITS.map(String::from).to_vec()),
        })),
        "setup" => Ok(Command::Setup {
            paths,
            image_bytes: parse_size(size.as_deref().unwrap_or(DEFAULT_IMAGE_SIZE))?,
        }),
        "pair-code" => Ok(Command::PairCode(paths)),
        "recover" => Ok(Command::Recover(paths)),
        "grow" => Ok(Command::Grow {
            image_bytes: parse_size(&positional[0])?,
            paths,
        }),
        "install" => Ok(Command::Install {
            folder: PathBuf::from(&positional[0]),
            paths,
        }),
        other => Err(format!("unknown command {other}")),
    }
}

fn parse_port(value: &str) -> Result<u16, String> {
    value.parse().map_err(|_| format!("{value} is not a port"))
}

/// `200G`, `512M`, `1T` (binary units) or plain bytes.
pub fn parse_size(text: &str) -> Result<u64, String> {
    let (number, unit_bytes) = match text.char_indices().last() {
        Some((index, 'K')) => (&text[..index], 1 << 10),
        Some((index, 'M')) => (&text[..index], 1 << 20),
        Some((index, 'G')) => (&text[..index], 1 << 30),
        Some((index, 'T')) => (&text[..index], 1u64 << 40),
        _ => (text, 1),
    };
    number
        .parse::<u64>()
        .ok()
        .and_then(|number| number.checked_mul(unit_bytes))
        .filter(|bytes| *bytes > 0)
        .ok_or_else(|| format!("{text} is not a size like 200G"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_line(line: &str) -> Result<Command, String> {
        parse(line.split_whitespace().map(String::from))
    }

    #[test]
    fn serve_reads_its_flags_and_defaults_to_spec_paths() {
        let Command::Serve(settings) =
            parse_line("serve --listen 100.64.0.1 --data /tmp/d").unwrap()
        else {
            panic!("not serve")
        };
        assert_eq!(settings.listen, "100.64.0.1".parse::<IpAddr>().unwrap());
        assert_eq!((settings.port, settings.pair_port), (7443, 7444));
        assert_eq!(settings.paths.data, PathBuf::from("/tmp/d"));
        assert_eq!(
            settings.paths.devices_file(),
            PathBuf::from("/var/lib/aio-unlock/shared/devices.json")
        );
        assert_eq!(settings.units.last().unwrap(), "aio.service");
    }

    #[test]
    fn console_commands_parse() {
        assert_eq!(
            parse_line("grow 300G").unwrap(),
            Command::Grow {
                paths: Paths::default(),
                image_bytes: 300 << 30
            }
        );
        assert_eq!(
            parse_line("setup").unwrap(),
            Command::Setup {
                paths: Paths::default(),
                image_bytes: 200 << 30
            }
        );
        assert_eq!(
            parse_line("pair-code").unwrap(),
            Command::PairCode(Paths::default())
        );
        assert_eq!(
            parse_line("install ./app-mail").unwrap(),
            Command::Install {
                paths: Paths::default(),
                folder: PathBuf::from("./app-mail")
            }
        );
    }

    #[test]
    fn refuses_what_it_cannot_use() {
        assert!(parse_line("serve").unwrap_err().contains("--listen"));
        assert!(
            parse_line("serve --listen nowhere")
                .unwrap_err()
                .contains("IP address")
        );
        assert!(
            parse_line("setup --listen 1.2.3.4")
                .unwrap_err()
                .contains("unknown argument")
        );
        assert!(parse_line("grow").is_err());
        assert!(parse_line("grow 0G").is_err());
        assert!(parse_line("install").is_err());
        assert!(parse_line("open").unwrap_err().contains("unknown command"));
    }
}
