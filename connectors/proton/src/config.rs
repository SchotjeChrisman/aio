//! `config.json` in the connector's data folder: the one account it serves.

use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::error::Error;

const CONFIG_FILE: &str = "config.json";

#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct Config {
    pub account: String,
    pub host: String,
    pub port: u16,
    pub user: String,
    /// The Bridge container's socket folder. With it, IMAP runs over STARTTLS pinned to
    /// Bridge's certificate and a missing password is got by signing in through Bridge;
    /// without it (the development fixture) IMAP stays plain.
    #[serde(default)]
    pub bridge: Option<PathBuf>,
    /// SMTP on the same host as IMAP: Bridge's forwarded port 25 (STARTTLS when `bridge` is
    /// set, plain otherwise).
    #[serde(default = "default_smtp_port")]
    pub smtp_port: u16,
    /// The account's mail address, sent as From; `user` when absent (Bridge's IMAP user is
    /// the address, the development fixture's is not).
    #[serde(default)]
    pub address: Option<String>,
}

const SMTP_PORT: u16 = 25;

fn default_smtp_port() -> u16 {
    SMTP_PORT
}

impl Config {
    pub fn from_address(&self) -> &str {
        self.address.as_deref().unwrap_or(&self.user)
    }
}

pub fn read_config(data_dir: &Path) -> Result<Config, Error> {
    let text = std::fs::read_to_string(data_dir.join(CONFIG_FILE))?;
    serde_json::from_str(&text).map_err(|error| Error::Invalid(format!("{CONFIG_FILE}: {error}")))
}
