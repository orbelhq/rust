//! The `orbel` command of the project.

use std::error::Error;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::{Value, json};

type Test = Result<(), Box<dyn Error>>;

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
