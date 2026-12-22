---
name: orbel-endpoint
description: Add or change an endpoint of an Orbel Rust API. Use when adding a route, a handler, path parameters or a status code.
---

# Add an endpoint

1. The input, if any, in `src/<domain>/application.rs`: a struct `PublishProduct` with
   `#[derive(Debug, Deserialize, JsonSchema)]` and its rules in `#[schemars(...)]`.
2. The rule in the model, `Product::publish(&mut self)`, which changes it or refuses with a `ProductRefusal`, and its use case in
   the service, `self.0.try_update(id, Product::publish)`, as `Users::deactivate`. A new failure is a variant of
   `ProductRefusal` or `ProductError`; a domain that `make resource` has just written
   has none: write it as `UserError`, with its `From<StorageError>`.
3. The handler in `src/<domain>/interface.rs`, an async function of up to four extractors, the body last.
   `From<ProductError> for Problem` gives the status of the new failure.
4. One route in `src/<domain>/interface/routes.rs`: `.post("/products/{id}/publish", publish)`, then
   `.summary("Publish a product")`. The types of the handler give the input and the output to the OpenAPI document.
5. A test in `tests/feature/<domain>.rs`, then `cargo xtask check`.

| Read | With |
| --- | --- |
| The service, given by `.with_state(...)` of the router | `State(products): State<Products>` |
| `{id}` of the path | `Path(id): Path<i64>` |
| Two parameters of the path, in their order | `Path((user_id, slug)): Path<(i64, String)>` |
| The query string | `Query(query): Query<ListProducts>` |
| The page, `?page=2&per_page=20` | `paging: Paging` |
| The JSON body, validated | `Json(input): Json<CreateProduct>` |
| A form with files, validated | `Form(input): Form<CreateAvatar>` |
| Two of them in one argument, when there are more than four | `(Path(id), precondition): (Path<i64>, Precondition)` |

What the handler returns is in the skill `orbel-response`.
