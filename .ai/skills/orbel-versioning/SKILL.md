---
name: orbel-versioning
description: Version the routes of an Orbel Rust API and document them. Use when a change would break clients, when adding /v2, or when deprecating a version.
---

# Versions

- `V1` in `src/routes/api.rs` lists the domains of version 1, served under `/v1`: `crate::products::routes`. A client can also send `Accept-Version: 1` on a path without prefix.
- A breaking change goes in a new version: `cargo run --bin orbel -- version new` starts `V2` with
  the domains of `V1`, and serves it with `.version(2, served(V2, &context))`.
  Adding a field to an answer or a route is not breaking.
- A route that changes in version 2 has its own handler: write the routes of the domain in version 2 beside the first ones,
  `src/products/interface/routes_v2.rs`, give them in the façade, and list `crate::products::routes_v2` in `V2`. The other
  domains stay, and serve the same routes in both.
- Deprecate an old version: `cargo run --bin orbel -- version deprecate 1 --sunset 2027-07-01` writes `.deprecate(1, ...)`
  in `src/routes/api.rs`; its answers carry the headers `Deprecation` and `Sunset`. It goes on answering until you remove it.
  The command adds the crate `time` to `Cargo.toml` for these dates.

# Documentation

- `cargo run --bin orbel -- openapi --output openapi.json` writes the OpenAPI 3.1 document; with `APP_DEBUG=true`,
  http://localhost:8000/docs shows it and tries the routes.
- The types of a handler give the input and the output of its route, and `.summary("...")` after the route says what it
  does. The doc comment of a field of an input or a response is its description in the document.
