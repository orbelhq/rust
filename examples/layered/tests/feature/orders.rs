//! The routes of the orders, as a client calls them.

use std::error::Error;

use orbel::header::{HeaderName, IF_MATCH};
use orbel::testing::Client;
use orbel::{HeaderValue, StatusCode};
use serde_json::{Value, json};

type Test = Result<(), Box<dyn Error + Send + Sync>>;

fn sent() -> Value {
    json!({ "customer": "Ada", "lines": [{ "product": "Lamp", "quantity": 2, "unit_price": 3550 }] })
}

/// A client of an API of its own, with the path of an order that was placed there.
async fn api_with_order() -> Result<(Client, String), Box<dyn Error + Send + Sync>> {
    let client = Client::new(app::api).await?;
    let placed = with_key(&client).post("/v1/orders", &sent()).await?;
    let path = placed.header("location").ok_or("no location")?.to_owned();

    Ok((client, path))
}

/// The client that sends this key with its orders.
fn with_key(client: &Client) -> Client {
    client.clone().with_header(HeaderName::from_static("idempotency-key"), HeaderValue::from_static("first"))
}

/// The client that read this version of the order.
fn reader(client: &Client, version: &'static str) -> Client {
    client.clone().with_header(IF_MATCH, HeaderValue::from_static(version))
}

#[tokio::test]
async fn places_an_order_with_its_total_then_shows_it() -> Test {
    let (client, path) = api_with_order().await?;
    let shown = client.get(&path).await?;
    let id = path.trim_start_matches("/v1/orders/");
    let lines = sent().get("lines").cloned();

    assert_eq!((shown.status(), shown.header("etag")), (StatusCode::OK, Some("\"1\"")));
    assert_eq!(
        shown.at("/data")?,
        json!({ "id": id, "customer": "Ada", "lines": lines, "status": "placed", "total": 7100 })
    );
    Ok(())
}

#[tokio::test]
async fn places_one_order_for_a_key() -> Test {
    let (client, path) = api_with_order().await?;
    let mut other = sent();
    *other.get_mut("customer").ok_or("no customer")? = json!("Grace");
    let again = with_key(&client).post("/v1/orders", &sent()).await?;
    let refused = with_key(&client).post("/v1/orders", &other).await?;

    assert_eq!((again.status(), again.header("location")), (StatusCode::CREATED, Some(path.as_str())));
    assert_eq!(refused.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(client.post("/v1/orders", &sent()).await?.status(), StatusCode::BAD_REQUEST);
    Ok(())
}

#[tokio::test]
async fn pays_an_order_on_the_version_that_the_client_read() -> Test {
    let (client, path) = api_with_order().await?;
    let reader = reader(&client, "\"1\"");
    let paid = reader.post(&format!("{path}/pay"), &json!({})).await?;
    let late = reader.post(&format!("{path}/cancel"), &json!({})).await?;

    assert_eq!((paid.status(), paid.at("/data/status")?), (StatusCode::OK, json!("paid")));
    assert_eq!(late.status(), StatusCode::PRECONDITION_FAILED);
    assert_eq!(late.at("/detail")?, "The order has changed since you read it.");
    Ok(())
}

#[tokio::test]
async fn does_not_cancel_a_paid_order() -> Test {
    let (client, path) = api_with_order().await?;
    reader(&client, "\"1\"").post(&format!("{path}/pay"), &json!({})).await?;
    let refused = reader(&client, "\"2\"").post(&format!("{path}/cancel"), &json!({})).await?;

    assert_eq!(refused.status(), StatusCode::CONFLICT);
    assert_eq!(refused.at("/detail")?, "The order is already paid.");
    Ok(())
}

#[tokio::test]
async fn changes_an_order_that_exists_on_a_version_that_was_read() -> Test {
    let (client, path) = api_with_order().await?;
    let unknown = "/v1/orders/0195f3a0-0000-7000-8000-000000000001";
    let blind = client.post(&format!("{path}/pay"), &json!({})).await?;
    let missing = reader(&client, "\"1\"").post(&format!("{unknown}/cancel"), &json!({})).await?;

    assert_eq!((blind.status(), missing.status()), (StatusCode::PRECONDITION_REQUIRED, StatusCode::NOT_FOUND));
    assert_eq!(client.get(unknown).await?.status(), StatusCode::NOT_FOUND);
    Ok(())
}
