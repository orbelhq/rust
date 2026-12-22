//! The users in a database, its migrations and its rows of development.

use std::path::Path;
use std::process::{Command, Output};

use orbel::StatusCode;
use orbel::testing::Client;
use serde_json::{Value, json};
use sqlx::SqlitePool;

use crate::support::{Test, add, in_database, names, sqlite};

/// Runs a command with its tables in a database of this folder.
fn orbel(folder: &Path, line: &[&str]) -> std::io::Result<Output> {
    let database = format!("sqlite:{}", folder.join("api.sqlite").display());
    let mut command = Command::new(env!("CARGO_BIN_EXE_orbel"));

    command.args(line).envs([("STORAGE_DRIVER", "database"), ("DATABASE_URL", &database)]).output()
}

#[test]
fn seeds_the_users_once() -> Test {
    let folder = tempfile::tempdir()?;
    let seeded = orbel(folder.path(), &["db", "seed"])?;
    let again = orbel(folder.path(), &["db", "seed"])?;

    assert_eq!(String::from_utf8(seeded.stdout)?, "Tables seeded.\n");
    assert_eq!(String::from_utf8(again.stderr)?, "a user already has this email\n");
    Ok(())
}

#[test]
fn lists_the_routes_and_the_migrations() -> Test {
    let folder = tempfile::tempdir()?;
    let routes = orbel(folder.path(), &["routes"])?;
    let migrated = orbel(folder.path(), &["migrate", "status", "--json"])?;
    let answer: Value = serde_json::from_slice(&migrated.stdout)?;
    let first = json!({ "name": "0001_create_users", "applied": true });

    assert!(String::from_utf8(routes.stdout)?.contains("List the users"));
    assert_eq!(answer.pointer("/migrations/0"), Some(&first));
    Ok(())
}

#[tokio::test]
async fn keeps_the_users_in_a_database_by_a_setting() -> Test {
    let folder = tempfile::tempdir()?;
    let client = Client::new(app::api(in_database(&sqlite(&folder))).await?);
    add(&client, "ada@example.com", "Ada").await?;
    client.patch("/v1/users/1", &json!({ "name": "Ada L." })).await?;

    // The next start finds the same users.
    let restarted = Client::new(app::api(in_database(&sqlite(&folder))).await?);
    assert_eq!(names(&restarted, "/v1/users").await?, ["Ada L."]);
    Ok(())
}

#[tokio::test]
async fn gives_an_email_to_one_user_only_in_a_database() -> Test {
    let folder = tempfile::tempdir()?;
    let client = Client::new(app::api(in_database(&sqlite(&folder))).await?);
    add(&client, "ada@example.com", "Ada").await?;
    let taken = add(&client, "ada@example.com", "Other").await?;
    let errors = json!({ "email": ["The email field is already taken."] });

    assert_eq!((taken.status(), taken.at("/errors")?), (StatusCode::UNPROCESSABLE_ENTITY, errors));
    Ok(())
}

#[tokio::test]
async fn needs_a_database_that_it_can_open() -> Test {
    assert!(app::api(in_database("sqlite:missing/folder/database.sqlite")).await.is_err());
    Ok(())
}

#[tokio::test]
async fn hides_the_cause_of_a_broken_database() -> Test {
    let folder = tempfile::tempdir()?;
    let client = Client::new(app::api(in_database(&sqlite(&folder))).await?);
    sqlx::query("DROP TABLE users").execute(&SqlitePool::connect(&sqlite(&folder)).await?).await?;
    let failed = client.get("/v1/users/1").await?;

    assert_eq!(failed.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert!(!String::from_utf8_lossy(failed.body()).contains("no such table"));
    Ok(())
}
