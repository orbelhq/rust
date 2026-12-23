---
name: orbel-endpoint
description: Add or change an endpoint of an Orbel Rust API. Use when adding a route, a handler, path parameters or a status code.
---

# Add an endpoint

1. The input in `src/<domain>/params.rs`: a struct `PublishParams` with `#[derive(Debug, Deserialize, JsonSchema)]` and its
   rules in `#[schemars(...)]`.
2. The use case in `service.rs`: `pub(crate) async fn publish(&self, id: i64, params: PublishParams) -> Result<Product,
   DomainError>`.
3. The handler in `handlers.rs`, an async function of up to three extractors, the body last.
4. The route, in the list of `routes.rs`:
   `post("/products/{id}/publish", handlers::publish).summary("Publish a product")`. The types of the handler give the input
   and the output to the OpenAPI document.
5. A test in `tests/feature/<domain>.rs`, then `cargo orbel check`.

| Read | With |
| --- | --- |
| The service, given by `.with_state(...)` of the routes | `State(service): State<ProductService>` |
| `{id}` of the path: an integer, a `Uuid` or a `String`, by its type | `Path(id): Path<i64>` |
| Two parameters of the path, in their order | `Path((user_id, slug)): Path<(i64, String)>` |
| The query string | `Query(params): Query<ListParams>` |
| The page, `?page=2&per_page=20` | `paging: Paging` |
| The JSON body, or a form with files | `Json(params): Json<CreateParams>`, `Form(params): Form<CreateParams>` |
| The session, on a route with `.require_session()` | `session: Session<SignedIn>` |
| Two of them in one argument, when there are more than three | `(Path(id), precondition): (Path<i64>, Precondition)` |

A `POST` or a `PATCH` that must not run twice, such as a payment, says `.idempotent()`: the client sends an
`Idempotency-Key`, and the same key gets the same answer. Its writes go through the tables and `app.storage()`, never in a
task that it spawns. Its table is a migration, `cargo orbel make migration create_idempotency_keys` ([its
SQL](https://github.com/orbelhq/rust/blob/0.x/examples/layered/database/migrations/0002_create_idempotency_keys.sql)).

What a handler returns is in the skill `orbel-response`.
