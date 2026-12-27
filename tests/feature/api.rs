//! The API whatever its domains: its binaries, its health, its limits and its document.

use std::error::Error;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::process::{Child, Command, Stdio};

use orbel::StatusCode;
use orbel::testing::Client;

type Test = Result<(), Box<dyn Error + Send + Sync>>;

/// Creates the tables of the API in this folder, and starts it on a free port.
///
/// Its address is in the line of log that says it serves.
fn start(folder: &Path) -> Result<(Child, String), Box<dyn Error + Send + Sync>> {
    let database = format!("sqlite:{}", folder.join("api.sqlite").display());
    let migrated = Command::new(env!("CARGO_BIN_EXE_orbel")).arg("migrate").env("DATABASE_URL", &database).output()?;
    assert!(migrated.status.success(), "{}", String::from_utf8_lossy(&migrated.stderr));
    let mut command = Command::new(env!("CARGO_BIN_EXE_app"));
    command.envs([("HOST", "127.0.0.1"), ("PORT", "0"), ("LOG_LEVEL", "info"), ("DATABASE_URL", &database)]);
    let mut api = command.stdout(Stdio::piped()).spawn()?;
    let mut log = BufReader::new(api.stdout.take().ok_or("no log")?).lines().map_while(Result::ok);
    let line = log.find(|line| line.contains("serving")).ok_or("no address")?;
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
    let folder = tempfile::tempdir()?;
    let (mut api, address) = start(folder.path())?;
    let answer = health(&address)?;
    Command::new("kill").arg(api.id().to_string()).status()?;

    assert!(api.wait()?.success());
    assert!(answer.ends_with(r#"{"data":{"status":"ok"}}"#), "{answer}");
    Ok(())
}

#[test]
fn runs_the_commands_of_the_project() -> Test {
    let listed = Command::new(env!("CARGO_BIN_EXE_orbel")).args(["routes", "--json"]).output()?;

    assert!(listed.status.success());
    assert!(listed.stdout.starts_with(br#"{"routes":["#));
    Ok(())
}

#[tokio::test]
async fn tells_that_it_is_ready() -> Test {
    let client = Client::new(app::api).await?;

    assert_eq!(client.get("/ready").await?.status(), StatusCode::OK);
    Ok(())
}

#[tokio::test]
async fn limits_each_client_to_60_requests_a_minute() -> Test {
    let answer = Client::new(app::api).await?.get("/v1/unknown").await?;

    assert_eq!(answer.header("ratelimit-policy"), Some(r#""60-per-60s";q=60;w=60"#));
    assert!(answer.header("ratelimit").is_some_and(|left| left.starts_with(r#""60-per-60s";a=59;w="#)));
    Ok(())
}
