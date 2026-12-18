//! Test helper, not part of AIO: stands in for an app or connector in the runner's tests.
//! It connects the runner's socket (`AIO_SOCKET`) to the Unix socket named by its one
//! argument, where a test speaks the envelope protocol, and exits when either side closes,
//! so a test crashes "the process" by closing its end.

use std::io;

use tokio::net::UnixStream;

#[tokio::main(flavor = "current_thread")]
async fn main() -> io::Result<()> {
    let test_socket = std::env::args().nth(1).expect("usage: aio-test-pipe <test socket>");
    let runner_socket = std::env::var("AIO_SOCKET").expect("AIO_SOCKET is set by the runner");
    let (mut runner_read, mut runner_write) = UnixStream::connect(runner_socket).await?.into_split();
    let (mut test_read, mut test_write) = UnixStream::connect(test_socket).await?.into_split();
    tokio::select! {
        copied = tokio::io::copy(&mut runner_read, &mut test_write) => copied?,
        copied = tokio::io::copy(&mut test_read, &mut runner_write) => copied?,
    };
    Ok(())
}
