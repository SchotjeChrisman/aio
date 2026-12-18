//! `config.json` in the connector's data folder: the one account it serves.

use std::path::Path;

use serde::Deserialize;

use crate::error::Error;

const CONFIG_FILE: &str = "config.json";

#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct Config {
    pub account: String,
    pub host: String,
    pub port: u16,
    pub user: String,
}

pub fn read_config(data_dir: &Path) -> Result<Config, Error> {
    let text = std::fs::read_to_string(data_dir.join(CONFIG_FILE))?;
    serde_json::from_str(&text).map_err(|error| Error::Invalid(format!("{CONFIG_FILE}: {error}")))
}
