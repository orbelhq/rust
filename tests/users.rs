//! The routes of the users, as a client calls them.

use std::error::Error;
use std::path::Path;

use orbel::testing::{Answer, Client};
use orbel::{Config, Secret, StatusCode, StorageDriver};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use tempfile::TempDir;

type Test = Result<(), Box<dyn Error>>;

/// The default settings, with the tables in JSON files of this folder.
fn in_files(folder: &Path) -> Config {
    Config { storage_path: folder.into(), ..Config::default() }
}

/// The default settings, with the tables in the database of this address.
fn in_database(url: &str) -> Config {
    Config { storage_driver: StorageDriver::Database, database_url: Some(Secret::new(url)), ..Config::default() }
}

/// The address of a new database of this folder.
fn sqlite(folder: &TempDir) -> String {
    format!("sqlite:{}", folder.path().join("database.sqlite").display())
}

/// A client of an API where Ada was created, in JSON files that last as long as their folder.
async fn with_ada() -> Result<(TempDir, Client), Box<dyn Error>> {
    let folder = tempfile::tempdir()?;
    let client = Client::new(app::api(in_files(folder.path())).await?);
    let created = add(&client, "ada@example.com", "Ada").await?;

    assert_eq!(created.status(), StatusCode::CREATED);
    assert_eq!(created.header("location"), Some("/v1/users/1"));
    Ok((folder, client))
}

async fn add(client: &Client, email: &str, name: &str) -> Result<Answer, Box<dyn Error>> {
    client.post("/v1/users", &json!({ "email": email, "name": name })).await
}

/// The names of the users that `GET path` lists.
async fn names(client: &Client, path: &str) -> Result<Vec<Value>, Box<dyn Error>> {
    let users: Vec<Value> = serde_json::from_value(client.get(path).await?.at("/data")?)?;

    Ok(users.iter().filter_map(|user| user.get("name").cloned()).collect())
}

#[tokio::test]
async fn shows_a_user() -> Test {
    let (_folder, client) = with_ada().await?;
    let shown = client.get("/v1/users/1").await?;

    assert_eq!(shown.at("/data")?, json!({ "id": 1, "email": "ada@example.com", "name": "Ada" }));
    Ok(())
}

#[tokio::test]
async fn changes_only_the_fields_sent() -> Test {
    let (_folder, client) = with_ada().await?;
    let changed = client.patch("/v1/users/1", &json!({ "name": "Ada L." })).await?;

    assert_eq!(changed.at("/data")?, json!({ "id": 1, "email": "ada@example.com", "name": "Ada L." }));
    assert_eq!(client.get("/v1/users/1").await?.body(), changed.body());
    Ok(())
}

#[tokio::test]
async fn forgets_a_deleted_user() -> Test {
    let (_folder, client) = with_ada().await?;

    assert_eq!(client.delete("/v1/users/1").await?.status(), StatusCode::NO_CONTENT);
    assert_eq!(client.get("/v1/users/1").await?.at("/detail")?, "User 1 does not exist.");
    assert_eq!(client.delete("/v1/users/1").await?.status(), StatusCode::NOT_FOUND);
    assert_eq!(client.patch("/v1/users/1", &json!({})).await?.status(), StatusCode::NOT_FOUND);
    Ok(())
}

#[tokio::test]
async fn refuses_to_change_a_version_that_the_client_has_not_read() -> Test {
    let (_folder, client) = with_ada().await?;
    let stale = client.clone().with_header("if-match".parse()?, "\"stale\"".parse()?);

    assert_eq!(stale.patch("/v1/users/1", &json!({ "name": "X" })).await?.status(), StatusCode::PRECONDITION_FAILED);
    assert_eq!(stale.delete("/v1/users/1").await?.status(), StatusCode::PRECONDITION_FAILED);
    assert_eq!(names(&client, "/v1/users").await?, ["Ada"]);
    Ok(())
}

#[tokio::test]
async fn sorts_and_pages_the_list() -> Test {
    let (_folder, client) = with_ada().await?;
    add(&client, "alan@example.com", "Alan").await?;
    add(&client, "aaron@example.com", "Aaron").await?;

    assert_eq!(names(&client, "/v1/users?sort=id&page=2&per_page=2").await?, ["Aaron"]);
    assert_eq!(names(&client, "/v1/users?sort=-id").await?, ["Aaron", "Alan", "Ada"]);
    assert_eq!(names(&client, "/v1/users?sort=name").await?, ["Aaron", "Ada", "Alan"]);
    assert_eq!(names(&client, "/v1/users?sort=-name").await?, ["Alan", "Ada", "Aaron"]);
    Ok(())
}

#[tokio::test]
async fn filters_the_list_by_name() -> Test {
    let (_folder, client) = with_ada().await?;
    add(&client, "alan@example.com", "Alan").await?;

    assert_eq!(names(&client, "/v1/users?name=Ada").await?, ["Ada"]);
    Ok(())
}

#[tokio::test]
async fn counts_the_users_of_a_list() -> Test {
    let (_folder, client) = with_ada().await?;
    let listed = client.get("/v1/users").await?;

    assert_eq!(listed.at("/meta")?, json!({ "page": 1, "per_page": 20, "total": 1, "last_page": 1 }));
    Ok(())
}

#[tokio::test]
async fn gives_an_email_to_one_user_only() -> Test {
    let (_folder, client) = with_ada().await?;
    let taken = add(&client, "ada@example.com", "Other").await?;
    let errors = json!({ "email": ["The email field is already taken."] });
    add(&client, "alan@example.com", "Alan").await?;

    assert_eq!((taken.status(), taken.at("/errors")?), (StatusCode::UNPROCESSABLE_ENTITY, errors));
    assert_eq!(
        client.patch("/v1/users/2", &email("ada@example.com")).await?.status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(client.patch("/v1/users/1", &email("ada@example.com")).await?.status(), StatusCode::OK);
    Ok(())
}

fn email(address: &str) -> Value {
    json!({ "email": address })
}

#[tokio::test]
async fn reports_every_wrong_field() -> Test {
    let (_folder, client) = with_ada().await?;
    let refused = add(&client, "not-an-email", "").await?;
    let errors = json!({
        "email": ["The email field must be a valid email address."],
        "name": ["The name field must be at least 1 characters."]
    });

    assert_eq!((refused.status(), refused.at("/errors")?), (StatusCode::UNPROCESSABLE_ENTITY, errors));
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
async fn tells_that_it_is_ready() -> Test {
    let (_folder, client) = with_ada().await?;

    assert_eq!(client.get("/ready").await?.status(), StatusCode::OK);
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

#[tokio::test]
async fn describes_each_route_of_the_users() -> Test {
    let api = app::api(Config::default()).await?;
    let paths = api.openapi().get("paths").and_then(Value::as_object).ok_or("no paths")?;

    assert!(["/v1/users", "/v1/users/{id}"].iter().all(|path| paths.contains_key(*path)));
    Ok(())
}
