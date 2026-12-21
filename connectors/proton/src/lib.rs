//! The Proton connector: mail over IMAP through Bridge (SPEC 8.1).

pub mod account;
pub mod action_log;
pub mod bridge;
pub mod command_connection;
pub mod config;
pub mod cursor;
mod database;
pub mod error;
mod fault;
pub mod imap;
pub mod inbox_watch;
pub mod mail_service;
pub mod message_id;
pub mod parse;
pub mod pinned_tls;
pub mod runner_link;
pub mod sign_in;
pub mod smtp;
pub mod snapshots;
pub mod sync;
