---
name: orbel-response
description: Shape what an endpoint of an Orbel Rust API returns (public JSON, status codes, RFC 9457 errors). Use when writing the return value of a handler, a response or an error.
---

# Shape a response

| Return | Answer |
| --- | --- |
| `Ok(Resource(product.into()))`, a `Result<Resource<ProductResponse>>` | `200` with `{"data": ...}` |
| `Ok(page.map(ProductResponse::from))`, a `Result<Page<ProductResponse>>` | `200` with `data` and `meta` |
| `Ok(Created::new(target.member(product.id), product.into()))`, with `target: Target` | `201` with `Location` |
| `Ok(NoContent)` | `204` |
| `Err(Problem::new(StatusCode::CONFLICT, "Already published."))` | An RFC 9457 problem |

A handler never returns a model: `ProductResponse`, in `src/<domain>/interface.rs`, is the public contract, so the model can
change without breaking the clients. It derives `Serialize` and `JsonSchema`, and its `From<Product>` picks the public
fields.

The result is `orbel::Result`, whose error is a `Problem`: `?` turns the error of the domain into it. A `GET` answers an
`ETag`, and `304` to a matching `If-None-Match`. A change takes `precondition: Precondition` and gives
`unchanged(precondition)` to the use case, which checks it in the write with `try_update` or `try_delete`: `412` when
`If-Match` names another version than the stored one.

# Errors

The use case returns the error of the domain, `ProductError`, never a status: `cargo xtask check` refuses a `Problem` out
of `interface`. There, `From<ProductError> for Problem` gives the status of each variant with a sentence that says what is
wrong: `404` for a missing row, `409` for a rule that refuses, `403` for a forbidden action. Its `match` is exhaustive: a new
refusal does not compile without a status. Only `update` and `delete` return the error of the check that they are given, such
as the `412` of `If-Match`, whose type they do not name. The `422` of an input comes from its `schemars` rules: build one
by hand only for what the table alone knows, as `email_taken` of the users. Any
other error answers `500`, is logged, and shows its cause only when `APP_DEBUG=true`.
