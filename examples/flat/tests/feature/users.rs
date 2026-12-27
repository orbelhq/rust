//! The routes of the users, as a client calls them.

use std::error::Error;

use orbel::StatusCode;
use orbel::header::IF_MATCH;
use orbel::testing::Client;
use serde_json::{Value, json};

type Test = Result<(), Box<dyn Error + Send + Sync>>;

fn ada() -> Value {
    json!({ "id": 1, "email": "ada@example.com", "name": "Ada", "active": true })
}

/// A client of an API of its own, where Ada was created.
async fn api_with_ada() -> Result<Client, Box<dyn Error + Send + Sync>> {
    let client = Client::new(app::api).await?;
    client.post("/v1/users", &json!({ "email": "ada@example.com", "name": "Ada" })).await?;

    Ok(client)
}

#[tokio::test]
async fn lists_the_users_with_their_page() -> Test {
    let client = api_with_ada().await?;
    client.post("/v1/users", &json!({ "email": "alan@example.com", "name": "Alan" })).await?;
    let listed = client.get("/v1/users?name=Ada&sort=-id").await?;
    let sorted = client.get("/v1/users?sort=-name").await?;

    assert_eq!(listed.at("/data")?, json!([ada()]));
    assert_eq!(listed.at("/meta")?, json!({ "page": 1, "per_page": 20, "total": 1, "last_page": 1 }));
    assert_eq!(sorted.at("/data/0/name")?, "Alan");
    Ok(())
}

#[tokio::test]
async fn creates_a_user_with_its_location_active() -> Test {
    let sent = json!({ "email": "ada@example.com", "name": "Ada", "active": false });
    let created = Client::new(app::api).await?.post("/v1/users", &sent).await?;

    assert_eq!((created.status(), created.header("location")), (StatusCode::CREATED, Some("/v1/users/1")));
    assert_eq!(created.at("/data")?, ada());
    Ok(())
}

#[tokio::test]
async fn shows_and_changes_a_user() -> Test {
    let client = api_with_ada().await?;
    let changed = client.patch("/v1/users/1", &json!({ "name": "Ada L" })).await?;

    assert_eq!(changed.at("/data/name")?, "Ada L");
    assert_eq!(client.patch("/v1/users/1", &json!({ "email": "a@example.com" })).await?.at("/data/name")?, "Ada L");
    assert_eq!(client.get("/v1/users/1").await?.at("/data/email")?, "a@example.com");
    Ok(())
}

#[tokio::test]
async fn forgets_a_deleted_user() -> Test {
    let client = api_with_ada().await?;

    assert_eq!(client.delete("/v1/users/1").await?.status(), StatusCode::NO_CONTENT);
    assert_eq!(client.get("/v1/users/1").await?.status(), StatusCode::NOT_FOUND);
    Ok(())
}

#[tokio::test]
async fn names_every_wrong_field() -> Test {
    let refused = Client::new(app::api).await?.post("/v1/users", &json!({ "email": "ada" })).await?;
    let errors = json!({
        "email": ["The email field must be a valid email address."],
        "name": ["The name field is required."]
    });

    assert_eq!((refused.status(), refused.at("/errors")?), (StatusCode::UNPROCESSABLE_ENTITY, errors));
    Ok(())
}

#[tokio::test]
async fn gives_an_email_to_one_user_whatever_its_case() -> Test {
    let other = json!({ "email": "Ada@Example.com", "name": "Other" });
    let taken = api_with_ada().await?.post("/v1/users", &other).await?;
    let errors = json!({ "email": ["The email field is already taken."] });

    assert_eq!((taken.status(), taken.at("/errors")?), (StatusCode::UNPROCESSABLE_ENTITY, errors));
    Ok(())
}

#[tokio::test]
async fn refuses_a_write_on_a_version_that_the_client_did_not_read() -> Test {
    let client = api_with_ada().await?;
    let tag = client.get("/v1/users/1").await?.header("etag").unwrap_or_default().parse()?;
    let reader = client.clone().with_header(IF_MATCH, tag);
    let first = reader.patch("/v1/users/1", &json!({ "name": "Ada L" })).await?;
    let late = reader.delete("/v1/users/1").await?;

    assert_eq!((first.status(), late.status()), (StatusCode::OK, StatusCode::PRECONDITION_FAILED));
    Ok(())
}

#[tokio::test]
async fn deactivates_a_user_once() -> Test {
    let client = api_with_ada().await?;
    let first = client.post("/v1/users/1/deactivate", &json!({})).await?;
    let second = client.post("/v1/users/1/deactivate", &json!({})).await?;

    assert_eq!((first.status(), first.at("/data/active")?), (StatusCode::OK, json!(false)));
    assert_eq!(second.status(), StatusCode::CONFLICT);
    assert_eq!(second.at("/detail")?, "The user is already deactivated.");
    Ok(())
}
