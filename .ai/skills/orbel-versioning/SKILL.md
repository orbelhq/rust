---
name: orbel-versioning
description: Version the routes of an Orbel Rust API and document them. Use when a change would break clients, when adding /v2, or when deprecating a version.
---

# Versions

- `.version(1, products::routes)` in `src/bootstrap/routes.rs` serves the routes of a domain under `/v1`: one line per domain in
  each version. A client can also send `Accept-Version: 1` on a path without a prefix.
- A breaking change goes in a new version: `cargo orbel version new` copies the lines of the last one as `.version(2, ...)`.
  Write what differs in a module of its own, such as `src/products_v2.rs` with its `routes`, `handlers` and `response`,
  which call the `ProductService` of `products`. List `products_v2::routes` there in place of `products::routes`. Adding a
  field to an answer or a route is not breaking.
- Deprecate an old version: `cargo orbel version deprecate --sunset=2027-07-01 1` writes `.deprecate(1, since, sunset)` next
  to it; its answers carry the headers `Deprecation` and `Sunset`. It goes on answering until you remove it.
  `.deprecation_link(1, "https://example.com/changes/v2")` links the page that explains its end.

# Documentation

- `cargo orbel openapi --output=openapi.json` writes the OpenAPI 3.1 document; with `APP_DEBUG=true`,
  http://localhost:8000/docs shows it and lets you try the routes.
- The types of a handler give the input and the output of its route, and `.summary("...")` names the operation. The doc
  comment of a field of an input or a response is its description in the document.
