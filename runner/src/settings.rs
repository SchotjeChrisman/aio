//! The runner's command-line arguments and the paths derived from them.

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::path::PathBuf;

pub const USAGE: &str = "usage: aio-runner --data <dir> --run <dir> --listen <addr:port> \
--certificate <server.crt> --devices <devices.json> [--process-group <name>=<gid>]...";

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    /// The volume's `aio/` folder: processes/, runner/, apps/, connectors/, keychain.json.
    pub data: PathBuf,
    /// Where the process sockets live.
    pub run: PathBuf,
    pub listen: SocketAddr,
    /// The server certificate; its key is `<data>/runner/server.key`.
    pub certificate: PathBuf,
    pub devices: PathBuf,
    /// A process that runs with this group instead of its own, to reach a socket folder
    /// shared by group (SPEC 1: `bridge-socket/` for conn-proton only). Set by the deployment,
    /// never by a manifest.
    pub process_groups: BTreeMap<String, u32>,
}

impl Settings {
    pub fn from_args(args: impl Iterator<Item = String>) -> Result<Self, String> {
        let (mut data, mut run, mut listen, mut certificate, mut devices) = (None, None, None, None, None);
        let mut process_groups = BTreeMap::new();
        let mut args = args;
        while let Some(flag) = args.next() {
            let value = args.next().ok_or_else(|| format!("{flag} needs a value"))?;
            match flag.as_str() {
                "--data" => data = Some(PathBuf::from(value)),
                "--run" => run = Some(PathBuf::from(value)),
                "--listen" => {
                    listen = Some(value.parse().map_err(|_| format!("--listen {value} is not addr:port"))?)
                }
                "--certificate" => certificate = Some(PathBuf::from(value)),
                "--devices" => devices = Some(PathBuf::from(value)),
                "--process-group" => {
                    let (name, gid) = parse_process_group(&value)?;
                    process_groups.insert(name, gid);
                }
                other => return Err(format!("unknown argument {other}")),
            }
        }
        Ok(Self {
            data: data.ok_or("--data is required")?,
            run: run.ok_or("--run is required")?,
            listen: listen.ok_or("--listen is required")?,
            certificate: certificate.ok_or("--certificate is required")?,
            devices: devices.ok_or("--devices is required")?,
            process_groups,
        })
    }

    pub fn processes_dir(&self) -> PathBuf {
        self.data.join("processes")
    }

    pub fn keychain_file(&self) -> PathBuf {
        self.data.join("keychain.json")
    }

    pub fn server_key_file(&self) -> PathBuf {
        self.data.join("runner/server.key")
    }

    pub fn actions_file(&self) -> PathBuf {
        self.data.join("runner/actions.sqlite")
    }

    /// Read by the unlock service, which waits for it after starting the units (SPEC 1, 2).
    pub fn ready_file(&self) -> PathBuf {
        self.data.join("run/ready")
    }

    pub fn uids_file(&self) -> PathBuf {
        self.data.join("runner/uids.json")
    }
}

fn parse_process_group(value: &str) -> Result<(String, u32), String> {
    let invalid = || format!("--process-group {value} is not <name>=<gid>");
    let (name, gid) = value.split_once('=').ok_or_else(invalid)?;
    let gid = gid.parse().map_err(|_| invalid())?;
    if name.is_empty() {
        return Err(invalid());
    }
    Ok((name.to_owned(), gid))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(line: &str) -> Result<Settings, String> {
        Settings::from_args(line.split_whitespace().map(String::from))
    }

    #[test]
    fn reads_every_argument() {
        let settings =
            parse("--data /d --run /r --listen 127.0.0.1:8443 --certificate /c.crt --devices /dev.json").unwrap();
        assert_eq!(settings.data, PathBuf::from("/d"));
        assert_eq!(settings.listen, "127.0.0.1:8443".parse().unwrap());
        assert_eq!(settings.server_key_file(), PathBuf::from("/d/runner/server.key"));
    }

    #[test]
    fn refuses_missing_unknown_and_malformed_arguments() {
        assert!(parse("--data /d").unwrap_err().contains("--run"));
        assert!(parse("--colour red").unwrap_err().contains("unknown"));
        assert!(parse("--listen nowhere").unwrap_err().contains("addr:port"));
        assert!(parse("--data").unwrap_err().contains("needs a value"));
    }

    #[test]
    fn reads_process_groups() {
        let base = "--data /d --run /r --listen 127.0.0.1:8443 --certificate /c.crt --devices /dev.json";
        let settings = parse(&format!("{base} --process-group conn-proton=65536")).unwrap();
        assert_eq!(settings.process_groups, BTreeMap::from([("conn-proton".to_string(), 65536)]));
        assert!(parse(&format!("{base} --process-group conn-proton")).unwrap_err().contains("<name>=<gid>"));
        assert!(parse(&format!("{base} --process-group =1")).unwrap_err().contains("<name>=<gid>"));
        assert!(parse(&format!("{base} --process-group a=-1")).unwrap_err().contains("<name>=<gid>"));
    }
}
