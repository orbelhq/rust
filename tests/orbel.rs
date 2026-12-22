//! The `orbel` command of the project.

use std::error::Error;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::Value;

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
    let routes: Value = serde_json::from_slice(&orbel(folder.path(), &["routes", "--json"])?.stdout)?;
    let migrated = orbel(folder.path(), &["migrate", "status"])?;

    assert_eq!(routes.pointer("/routes/0/path"), Some(&Value::from("/v1/users")));
    assert!(String::from_utf8(migrated.stdout)?.contains("0001_create_users  applied"));
    Ok(())
}
