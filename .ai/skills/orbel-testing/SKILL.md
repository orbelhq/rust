---
name: orbel-testing
description: Test an Orbel Rust API with HTTP tests. Use when adding or changing an endpoint, or when cargo xtask check fails.
---

# Test

The tests of the routes are in `tests/feature/<domain>.rs`, which `tests/feature/main.rs` declares. `orbel::testing::Client` calls the API without a server:

```rust
#[tokio::test]
async fn creates_a_product() -> Test {
    let folder = tempfile::tempdir()?;
    let client = Client::new(app::api(in_files(folder.path())).await?);
    let created = client.post("/v1/products", &json!({ "name": "Lamp", "price": 35.5 })).await?;

    assert_eq!(created.status(), StatusCode::CREATED);
    assert_eq!(created.header("location"), Some("/v1/products/1"));
    assert_eq!(created.at("/data/name")?, "Lamp");
    Ok(())
}
```

- `Test` is `Result<(), Box<dyn Error>>` and `in_files` the settings with the tables in this folder, both of
  `tests/feature/support.rs`. A test uses `?`, never `unwrap`. The limits of AGENTS.md hold for tests too.
- Each test keeps its tables in a folder of its own, alive as long as its variable. A test that writes sessions, a cache
  or files sets `session_path`, `cache_path` and `upload_path` there too.
- `answer.at("/errors/email")` reads one place of the JSON, by its JSON pointer; `answer.json::<T>()` reads the whole.
- A test reads the answer of a command with `--json` when it has columns: they move with the names in them.
- A header sent with every request:
  `client.with_header(header::AUTHORIZATION, format!("Bearer {token}").parse()?)`.
- Upload:
  `client.post_form("/v1/avatars", MultipartForm::new().text("name", "Ada").file("avatar", "ada.png", png))`.
- A setup shared by tests is a function that returns the folder and the client, as `with_ada()` in `tests/feature/support.rs`.
- Every line runs in a test: an uncovered one is a behaviour to test, or code to remove.
- A test is never skipped, weakened or mocked to pass: fix the code.
