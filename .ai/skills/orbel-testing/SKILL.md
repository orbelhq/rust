---
name: orbel-testing
description: Test an Orbel Rust API with HTTP tests. Use when adding or changing an endpoint, or when `cargo orbel check` fails.
---

# Test

`tests/feature/<domain>.rs` calls the routes of a domain as a client does, and `tests/feature/main.rs` declares it. The API
as a whole, such as `/health`, is in `tests/feature/api.rs`. The tests keep the limits of AGENTS.md.

```rust
#[tokio::test]
async fn names_the_missing_field() -> Test {
    let refused = Client::new(app::api).await?.post("/v1/products", &json!({ "name": "Lamp" })).await?;

    assert_eq!(refused.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(refused.at("/errors/price")?, json!(["The price field is required."]));
    Ok(())
}
```

- `Client::new(app::api)` gives each test an API of its own: a database whose tables the migrations just created, an
  empty cache and empty uploads. It calls the API without a server: `get`, `post`, `put`, `patch`, `delete`.
- With SQLite, the database of the tests is in memory. On PostgreSQL or MySQL, it is `app_test` beside the `app` of
  `DATABASE_URL`: create it once. One client has it at a time, so make one client in a test.
- `client.api().seed().await?` runs the seeds.
- `Test` is `Result<(), Box<dyn Error + Send + Sync>>`: a test uses `?`, never `unwrap`.
- `answer.at("/data/name")` reads one place of the JSON, by its JSON pointer; `answer.json::<T>()` reads the whole.
- A closure changes the settings: `Client::new(|config| app::api(Config { debug: true, ..config }))`.
- A header for one request:
  `client.request(Method::POST, "/v1/orders/1/pay").header(header::IF_MATCH, "\"1\"").send().await?`; `.json(&body)` sends a
  body.
- A header sent with every request:
  `client.with_header(header::AUTHORIZATION, format!("Bearer {token}").parse()?)`.
- Upload: `client.post_form("/v1/avatars", MultipartForm::new().text("name", "Ada").file("avatar", "ada.png", png))`.
- A setup shared by tests is a function that returns the client: `api_with_ada()`.
- A rule with many cases is tested on the model, without HTTP, in a `mod tests` beside it.
- Cover the success with its whole body, each rule that refuses, and an unknown id. Every line runs in a test: an uncovered
  one is a behaviour to test, or code to remove. A test is never skipped, weakened or mocked to pass: fix the code.
