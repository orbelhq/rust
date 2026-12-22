//! The routes of the users, as a client calls them.

use std::error::Error;
use std::path::Path;
use std::{env, fs, process};

use orbel::testing::{Answer, Client};
use orbel::{Config, Secret, StatusCode};
use serde_json::{Value, json};
use sqlx::SqlitePool;

type Test = Result<(), Box<dyn Error>>;

/// The default settings, with this database.
fn with_database(url: &str) -> Config {
    Config { database_url: Some(Secret::new(url)), ..Config::default() }
}

/// A client of an API where Ada was created.
async fn with_ada() -> Result<Client, Box<dyn Error>> {
    let client = Client::new(app::api(with_database("sqlite::memory:")).await?);
    let created = add(&client, "ada@example.com", "Ada").await?;

    assert_eq!(created.status(), StatusCode::CREATED);
    assert_eq!(created.header("location"), Some("/v1/users/1"));
    Ok(client)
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
    let shown = with_ada().await?.get("/v1/users/1").await?;

    assert_eq!(shown.at("/data")?, json!({ "id": 1, "email": "ada@example.com", "name": "Ada" }));
    Ok(())
}

#[tokio::test]
async fn changes_only_the_fields_sent() -> Test {
    let client = with_ada().await?;
    let changed = client.patch("/v1/users/1", &json!({ "name": "Ada L." })).await?;

    assert_eq!(changed.at("/data")?, json!({ "id": 1, "email": "ada@example.com", "name": "Ada L." }));
    assert_eq!(client.get("/v1/users/1").await?.body(), changed.body());
    Ok(())
}

#[tokio::test]
async fn forgets_a_deleted_user() -> Test {
    let client = with_ada().await?;

    assert_eq!(client.delete("/v1/users/1").await?.status(), StatusCode::NO_CONTENT);
    assert_eq!(client.get("/v1/users/1").await?.at("/detail")?, "User 1 does not exist.");
    assert_eq!(client.delete("/v1/users/1").await?.status(), StatusCode::NOT_FOUND);
    assert_eq!(client.patch("/v1/users/1", &json!({})).await?.status(), StatusCode::NOT_FOUND);
    Ok(())
}

#[tokio::test]
async fn refuses_to_change_a_version_that_the_client_has_not_read() -> Test {
    let client = with_ada().await?;
    let stale = client.clone().with_header("if-match".parse()?, "\"stale\"".parse()?);

    assert_eq!(stale.patch("/v1/users/1", &json!({ "name": "X" })).await?.status(), StatusCode::PRECONDITION_FAILED);
    assert_eq!(stale.delete("/v1/users/1").await?.status(), StatusCode::PRECONDITION_FAILED);
    assert_eq!(names(&client, "/v1/users").await?, ["Ada"]);
    Ok(())
}

#[tokio::test]
async fn filters_sorts_and_pages_the_list() -> Test {
    let client = with_ada().await?;
    add(&client, "alan@example.com", "Alan").await?;
    add(&client, "aaron@example.com", "Aaron").await?;

    assert_eq!(names(&client, "/v1/users?sort=id").await?, ["Ada", "Alan", "Aaron"]);
    assert_eq!(names(&client, "/v1/users?sort=-id&per_page=2").await?, ["Aaron", "Alan"]);
    assert_eq!(names(&client, "/v1/users?sort=name&per_page=2&page=2").await?, ["Alan"]);
    assert_eq!(names(&client, "/v1/users?name=Ada").await?, ["Ada"]);
    Ok(())
}

#[tokio::test]
async fn counts_the_users_of_a_list() -> Test {
    let listed = with_ada().await?.get("/v1/users").await?;

    assert_eq!(listed.at("/meta")?, json!({ "page": 1, "per_page": 20, "total": 1, "last_page": 1 }));
    Ok(())
}

#[tokio::test]
async fn gives_an_email_to_one_user_only() -> Test {
    let client = with_ada().await?;
    let taken = add(&client, "ADA@example.com", "Other").await?;
    add(&client, "alan@example.com", "Alan").await?;

    assert_eq!((taken.status(), taken.at("/detail")?), (StatusCode::CONFLICT, json!("The email is already taken.")));
    assert_eq!(client.patch("/v1/users/2", &email("ada@example.com")).await?.status(), StatusCode::CONFLICT);
    assert_eq!(client.patch("/v1/users/1", &email("ada@example.com")).await?.status(), StatusCode::OK);
    Ok(())
}

fn email(address: &str) -> Value {
    json!({ "email": address })
}

#[tokio::test]
async fn reports_every_wrong_field() -> Test {
    let refused = add(&with_ada().await?, "not-an-email", "").await?;
    let errors = json!({
        "email": ["The email field must be a valid email address."],
        "name": ["The name field must be at least 1 characters."]
    });

    assert_eq!((refused.status(), refused.at("/errors")?), (StatusCode::UNPROCESSABLE_ENTITY, errors));
    Ok(())
}

#[tokio::test]
async fn limits_each_client_to_60_requests_a_minute() -> Test {
    let answer = with_ada().await?.get("/v1/users").await?;

    assert_eq!(answer.header("ratelimit-limit"), Some("60"));
    Ok(())
}

#[tokio::test]
async fn needs_a_database_that_it_can_open() -> Test {
    let failure = |error: Box<dyn Error>| error.to_string();

    assert_eq!(app::api(Config::default()).await.map_err(failure).err().as_deref(), Some("DATABASE_URL is missing"));
    assert!(app::api(with_database("sqlite:missing/folder/database.sqlite")).await.is_err());
    Ok(())
}

/// A client of an API whose database, in `file`, lost its table of users while it runs.
async fn with_broken_database(file: &Path) -> Result<Client, Box<dyn Error>> {
    let url = format!("sqlite:{}", file.display());
    let client = Client::new(app::api(with_database(&url)).await?);
    sqlx::query("DROP TABLE users").execute(&SqlitePool::connect(&url).await?).await?;

    Ok(client)
}

#[tokio::test]
async fn hides_the_cause_of_a_broken_database() -> Test {
    let folder = env::temp_dir().join(format!("orbel-app-{}", process::id()));
    fs::create_dir_all(&folder)?;
    let failed = with_broken_database(&folder.join("database.sqlite")).await?.get("/v1/users/1").await?;
    fs::remove_dir_all(folder)?;

    assert_eq!(failed.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert!(!String::from_utf8_lossy(failed.body()).contains("no such table"));
    Ok(())
}

#[tokio::test]
async fn describes_each_route_of_the_users() -> Test {
    let api = app::api(with_database("sqlite::memory:")).await?;
    let paths = api.openapi().get("paths").and_then(Value::as_object).ok_or("no paths")?;

    assert_eq!(paths.keys().collect::<Vec<_>>(), ["/v1/users", "/v1/users/{id}"]);
    Ok(())
}
