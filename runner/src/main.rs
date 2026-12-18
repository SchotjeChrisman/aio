//! The runner binary: reads its arguments and runs until stopped.

use std::process::ExitCode;

use aio_runner::settings::{Settings, USAGE};

#[tokio::main]
async fn main() -> ExitCode {
    let settings = match Settings::from_args(std::env::args().skip(1)) {
        Ok(settings) => settings,
        Err(error) => {
            eprintln!("aio-runner: {error}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match aio_runner::run(settings).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("aio-runner: {error}");
            ExitCode::FAILURE
        }
    }
}
