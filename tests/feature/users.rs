//! The routes of the users, as a client calls them.

use orbel::StatusCode;
use serde_json::{Value, json};

use crate::support::{Test, add, names, with_ada};

#[tokio::test]
async fn shows_a_user() -> Test {
    let (_folder, client) = with_ada().await?;
    let shown = client.get("/v1/users/1").await?;

    assert_eq!(shown.at("/data")?, json!({ "id": 1, "email": "ada@example.com", "name": "Ada", "active": true }));
    Ok(())
}

#[tokio::test]
async fn changes_only_the_fields_sent() -> Test {
    let (_folder, client) = with_ada().await?;
    let changed = client.patch("/v1/users/1", &json!({ "name": "Ada L." })).await?;

    assert_eq!(changed.at("/data")?, json!({ "id": 1, "email": "ada@example.com", "name": "Ada L.", "active": true }));
    assert_eq!(client.get("/v1/users/1").await?.body(), changed.body());
    Ok(())
}

#[tokio::test]
async fn deactivates_a_user_once() -> Test {
    let (_folder, client) = with_ada().await?;

    let deactivated = client.post("/v1/users/1/deactivate", &json!({})).await?;
    assert_eq!((deactivated.status(), deactivated.body().is_empty()), (StatusCode::NO_CONTENT, true));
    assert_eq!(client.get("/v1/users/1").await?.at("/data/active")?, false);
    let refused = client.post("/v1/users/1/deactivate", &json!({})).await?;
    assert_eq!(
        (refused.status(), refused.at("/detail")?),
        (StatusCode::CONFLICT, "The user is already deactivated.".into())
    );
    assert_eq!(client.post("/v1/users/9/deactivate", &json!({})).await?.status(), StatusCode::NOT_FOUND);
    Ok(())
}

#[tokio::test]
async fn never_takes_the_state_of_a_user_from_a_client() -> Test {
    let (_folder, client) = with_ada().await?;
    let alan = json!({ "email": "alan@example.com", "name": "Alan", "active": false });

    assert_eq!(client.post("/v1/users", &alan).await?.at("/data/active")?, true);
    assert_eq!(client.patch("/v1/users/2", &json!({ "active": false })).await?.at("/data/active")?, true);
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

#[tokio::test]
async fn ignores_the_case_of_an_email() -> Test {
    let (_folder, client) = with_ada().await?;
    let alan = add(&client, "Alan@Example.com", "Alan").await?;
    let changed = client.patch("/v1/users/2", &email("ADA@example.com")).await?;

    assert_eq!(alan.at("/data/email")?, "alan@example.com");
    assert_eq!(add(&client, "Ada@example.com", "Other").await?.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(changed.status(), StatusCode::UNPROCESSABLE_ENTITY);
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
