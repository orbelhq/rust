---
name: orbel-response
description: Shape what an endpoint of an Orbel Rust API returns (public JSON, status codes, RFC 9457 errors). Use when writing the return value of a handler, a response or an error.
---

# Shape a response

| Return | Answer |
| --- | --- |
| `Ok(Resource(product.into()))`, a `Result<Resource<ProductResponse>>` | `200` with `{"data": ...}` |
| `Ok(page.map(Into::into))`, a `Result<Page<ProductResponse>>` | `200` with `data` and `meta` |
| `Ok(Created::new(product.into()))`, a `Result<Created<ProductResponse>>` | `201` with `Location`: the path of the request, then the `id` |
| `Ok(Created::at("/v1/files/a.png", ...))` | `201` with this location |
| `Ok(NoContent)` | `204` |

A handler never returns a model: `ProductResponse`, in `src/<domain>/response.rs`, is the public contract, so the model can
change without breaking the clients. It derives `Serialize` and `JsonSchema`, and its `From<Product>` picks the public
fields, in `snake_case`, hides the others and adds the computed ones.

A `GET` answers an `ETag`, and `304` to a matching `If-None-Match`. For a change, give
`precondition.on(ProductResponse::from)` to the service, which passes it to the row it holds: `412` when `If-Match` names
another version. A write whose handler takes no `Precondition` answers `412` to an `If-Match`, and
`.require_precondition()` on the route answers `428` to a write without it. A model with a version of its own shows it with
`Versioned { version, answer }`, checked by `precondition.version()`.

# Errors

| Refusal | Answer |
| --- | --- |
| An unknown id, a taken unique value | `404`, `422`, by the table itself |
| A wrong input | `422`, by its `schemars` rules: never build it by hand |
| `DomainError::refused("Already published.")`, in the model or the service | `409` |
| `DomainError::NotFound { .. }`, from the service of another domain | `404` |
| An error of a pure domain, with `impl From<OrderClosed> for DomainError` in its `module.rs` | `409` |
| `Problem::new(StatusCode::FORBIDDEN, "...")`, in a handler | The status, for a refusal of HTTP |

`DomainError` knows no HTTP, and `?` turns it into a problem document (RFC 9457) in a handler. Any other error answers
`500`, is logged, and shows its cause only when `APP_DEBUG=true`.
