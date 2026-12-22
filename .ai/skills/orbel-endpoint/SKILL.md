---
name: orbel-endpoint
description: Add or change an endpoint of an Orbel Rust API. Use when adding a route, a handler, path parameters or a status code.
---

# Add an endpoint

1. The input, if any, in `src/<domain>/application.rs`: a struct `PublishProduct` with
   `#[derive(Debug, Deserialize, JsonSchema)]` and its rules in `#[schemars(...)]`.
2. The rule in the service: `pub(crate) async fn publish(&self, id: i64, input: PublishProduct) -> Result<Product,
   ProductError>`. A new failure is a variant of `ProductError`.
3. The handler in `src/<domain>/interface.rs`, an async function of up to four extractors, the body last.
   `From<ProductError> for Problem` gives the status of the new failure.
4. One route in `products_routes` of `src/routes/v1.rs`: `.post("/products/{id}/publish", products::publish)`, then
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

| Return | Answer |
| --- | --- |
| `Ok(Resource(product.into()))`, a `Result<Resource<ProductResponse>>` | `200` with `{"data": ...}` |
| `Ok(page.map(ProductResponse::from))`, a `Result<Page<ProductResponse>>` | `200` with `data` and `meta` |
| `Ok(Created::new(target.member(product.id), product.into()))`, with `target: Target` | `201` with `Location` |
| `Ok(NoContent)` | `204` |
| `Err(Problem::new(StatusCode::CONFLICT, "Already published."))` | An RFC 9457 problem |

The result is `orbel::Result`, whose error is a `Problem`: `?` turns the error of the domain into it. A `GET` answers an
`ETag`, and `304` to a matching `If-None-Match`. A change takes `precondition: Precondition` and gives
`unchanged(precondition)` to the use case, which checks it in the write with `update_if` or `delete_if`: `412` when
`If-Match` names another version than the stored one.
