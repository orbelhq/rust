//! The binary of the API: it serves until it is told to stop.

use std::error::Error;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};

type Test = Result<(), Box<dyn Error>>;

/// Starts the API on a free port, and reads its address in its first line of log.
fn start() -> Result<(Child, String), Box<dyn Error>> {
    let mut command = Command::new(env!("CARGO_BIN_EXE_app"));
    let mut api = command
        .envs([("HOST", "127.0.0.1"), ("PORT", "0"), ("LOG_LEVEL", "info"), ("DATABASE_URL", "sqlite::memory:")])
        .stdout(Stdio::piped())
        .spawn()?;
    let mut line = String::new();
    BufReader::new(api.stdout.take().ok_or("no log")?).read_line(&mut line)?;
    let port = line.trim_end().rsplit(':').next().unwrap_or_default();
    let digits: String = port.chars().take_while(char::is_ascii_digit).collect();

    Ok((api, format!("127.0.0.1:{digits}")))
}

/// Asks for the health of the API, and reads its whole answer.
fn health(address: &str) -> io::Result<String> {
    let mut answer = String::new();
    let mut stream = TcpStream::connect(address)?;
    stream.write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")?;
    stream.read_to_string(&mut answer)?;

    Ok(answer)
}

#[test]
fn serves_until_a_sigterm() -> Test {
    let (mut api, address) = start()?;
    let answer = health(&address)?;
    Command::new("kill").arg(api.id().to_string()).status()?;

    assert!(api.wait()?.success());
    assert!(answer.ends_with(r#"{"data":{"status":"ok"}}"#), "{answer}");
    Ok(())
}
