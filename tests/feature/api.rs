//! The API whatever its domains: its binary, its health, its limits and its document.

use std::error::Error;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};

use orbel::{Config, StatusCode};
use serde_json::Value;

use crate::support::{Test, with_ada};

/// Starts the API on a free port, and reads its address in its first line of log.
fn start() -> Result<(Child, String), Box<dyn Error>> {
    let mut command = Command::new(env!("CARGO_BIN_EXE_app"));
    let mut api =
        command.envs([("HOST", "127.0.0.1"), ("PORT", "0"), ("LOG_LEVEL", "info")]).stdout(Stdio::piped()).spawn()?;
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

#[tokio::test]
async fn tells_that_it_is_ready() -> Test {
    let (_folder, client) = with_ada().await?;

    assert_eq!(client.get("/ready").await?.status(), StatusCode::OK);
    Ok(())
}

#[tokio::test]
async fn limits_each_client_to_60_requests_a_minute() -> Test {
    let (_folder, client) = with_ada().await?;
    let answer = client.get("/v1/users").await?;

    assert_eq!(answer.header("ratelimit-limit"), Some("60"));
    Ok(())
}

#[tokio::test]
async fn describes_each_route_of_the_users() -> Test {
    let api = app::api(Config::default()).await?;
    let paths = api.openapi().get("paths").and_then(Value::as_object).ok_or("no paths")?;

    assert!(["/v1/users", "/v1/users/{id}", "/v1/users/{id}/deactivate"].iter().all(|path| paths.contains_key(*path)));
    Ok(())
}
