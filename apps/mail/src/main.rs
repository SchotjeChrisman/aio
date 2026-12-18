use std::process::{Command, ExitCode};
use std::time::{SystemTime, UNIX_EPOCH};

use app_mail::{Clock, Config, time};

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("app-mail: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), aio_app::Error> {
    let data_dir = aio_app::data_dir()?;
    let config: Config = aio_app::read_config(&data_dir)?;
    let clock = Clock { utc_offset: utc_offset_of_tz(), now: unix_now };
    aio_app::run(app_mail::app(config, clock)).await
}

/// The current offset of the zone in `TZ`, as `date` reads it.
// ponytail: asks `date` instead of parsing tzdata; add a tz crate if `date` is missing.
fn utc_offset_of_tz() -> i64 {
    let printed = Command::new("date").arg("+%z").output();
    let offset = printed.ok().and_then(|output| time::parse_utc_offset(&String::from_utf8_lossy(&output.stdout)));
    offset.unwrap_or_else(|| {
        eprintln!("app-mail: the zone's offset is unknown; showing times in UTC");
        0
    })
}

fn unix_now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|elapsed| elapsed.as_secs() as i64).unwrap_or(0)
}
