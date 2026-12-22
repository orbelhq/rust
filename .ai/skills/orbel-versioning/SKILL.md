---
name: orbel-versioning
description: Version the routes of an Orbel Rust API and document them. Use when a change would break clients, when adding /v2, or when deprecating a version.
---

# Versions

- `src/routes/v1.rs` is version 1, served under `/v1`: a function for each domain, that `routes` calls with
  `.merge(products(storage))`. A client can also send `Accept-Version: 1` on a path without prefix.
- A breaking change goes in a new version: `cargo run --bin orbel -- version new` copies the last
  `src/routes/vN.rs` to the next one and declares it in `src/routes.rs` with `.version(2, v2::routes(&storage))`.
  Adding a field to an answer or a route is not breaking.
- Deprecate an old version: `cargo run --bin orbel -- version deprecate 1 --sunset 2027-07-01` writes `.deprecate(1, ...)`
  in `src/routes.rs`; its answers carry the headers `Deprecation` and `Sunset`. It goes on answering until you remove it.

# Documentation

- `cargo run --bin orbel -- openapi --output openapi.json` writes the OpenAPI 3.1 document; with `APP_DEBUG=true`,
  http://localhost:8000/docs shows it and tries the routes.
- The types of a handler give the input and the output of its route, and `.summary("...")` after the route says what it
  does. The doc comment of a field of an input or a response is its description in the document.
