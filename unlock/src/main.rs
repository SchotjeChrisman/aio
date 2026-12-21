//! The aio-unlock binary: `serve` for systemd, the other commands for root at the console.

use std::process::ExitCode;
use std::time::SystemTime;

use aio_unlock::console::{self, IssuedCode};
use aio_unlock::host::SystemHost;
use aio_unlock::settings::{self, Command, USAGE};

#[tokio::main]
async fn main() -> ExitCode {
    let command = match settings::parse(std::env::args().skip(1)) {
        Ok(command) => command,
        Err(error) => {
            eprintln!("aio-unlock: {error}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match run(command).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("aio-unlock: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn run(command: Command) -> Result<(), String> {
    match command {
        Command::Serve(settings) => aio_unlock::serve(settings)
            .await
            .map_err(|error| error.to_string()),
        Command::Setup { paths, image_bytes } => {
            let passphrase = console::read_new_passphrase()?;
            let report = console::setup(
                &paths,
                image_bytes,
                &SystemHost,
                passphrase.as_bytes(),
                SystemTime::now(),
            )?;
            println!(
                "Recovery key, shown only now; keep it offline:\n\n  {}\n",
                report.recovery_key
            );
            print_code(&report.code);
            Ok(())
        }
        Command::PairCode(paths) => {
            print_code(&console::issue_first_device_code(
                &paths,
                SystemTime::now(),
            )?);
            Ok(())
        }
        Command::Recover(paths) => {
            let recovery_key = console::read_secret("Recovery key: ")?;
            let passphrase = console::read_new_passphrase()?;
            console::recover(&paths, &SystemHost, &recovery_key, passphrase.as_bytes())?;
            println!("The passphrase is replaced; unlock from a paired device.");
            Ok(())
        }
        Command::Grow { paths, image_bytes } => {
            let passphrase = console::read_secret("Passphrase: ")?;
            console::grow(&paths, &SystemHost, image_bytes, passphrase.as_bytes())?;
            println!("The volume has grown to {image_bytes} bytes.");
            Ok(())
        }
        Command::Install { paths, folder } => {
            let name = aio_unlock::install::install(&paths, &SystemHost, &folder)?;
            println!("Installed {name}; the runner starts it.");
            Ok(())
        }
    }
}

fn print_code(issued: &IssuedCode) {
    println!("Pairing code for the first device: {}", issued.code);
    println!("Valid until {} (UTC).", issued.expires_at);
    println!(
        "Server fingerprint, to compare on the device: {}",
        issued.server_fingerprint
    );
}
