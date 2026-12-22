//! What the tests share: the clients of an API with its own tables.

use std::error::Error;
use std::path::Path;

use orbel::testing::{Answer, Client};
use orbel::{Config, Secret, StatusCode, StorageDriver};
use serde_json::{Value, json};
use tempfile::TempDir;

pub(crate) type Test = Result<(), Box<dyn Error>>;

/// The default settings, with the tables in JSON files of this folder.
pub(crate) fn in_files(folder: &Path) -> Config {
    Config { storage_path: folder.into(), ..Config::default() }
}

/// The default settings, with the tables in the database of this address.
pub(crate) fn in_database(url: &str) -> Config {
    Config { storage_driver: StorageDriver::Database, database_url: Some(Secret::new(url)), ..Config::default() }
}

/// The address of a new database of this folder.
pub(crate) fn sqlite(folder: &TempDir) -> String {
    format!("sqlite:{}", folder.path().join("database.sqlite").display())
}

/// A client of an API where Ada was created, in JSON files that last as long as their folder.
pub(crate) async fn with_ada() -> Result<(TempDir, Client), Box<dyn Error>> {
    let folder = tempfile::tempdir()?;
    let client = Client::new(app::api(in_files(folder.path())).await?);
    let created = add(&client, "ada@example.com", "Ada").await?;

    assert_eq!(created.status(), StatusCode::CREATED);
    assert_eq!(created.header("location"), Some("/v1/users/1"));
    Ok((folder, client))
}

pub(crate) async fn add(client: &Client, email: &str, name: &str) -> Result<Answer, Box<dyn Error>> {
    client.post("/v1/users", &json!({ "email": email, "name": name })).await
}

/// The names of the users that `GET path` lists.
pub(crate) async fn names(client: &Client, path: &str) -> Result<Vec<Value>, Box<dyn Error>> {
    let users: Vec<Value> = serde_json::from_value(client.get(path).await?.at("/data")?)?;

    Ok(users.iter().filter_map(|user| user.get("name").cloned()).collect())
}
