---
name: orbel-versioning
description: Version the routes of an Orbel Rust API and document them. Use when a change would break clients, when adding /v2, or when deprecating a version.
---

# Versions

- Orbel serves the `routes` that each domain exports under `/v1`. A client can also send `Accept-Version: 1` on a path
  without a prefix.
- A breaking change goes in a new version: `cargo orbel version new` writes `.versions(2)` in `src/bootstrap/app.rs`,
  which opens `/v2`. Every domain answers there as in version 1, until it exports `routes_v2`: write this function in
  `routes.rs`, with the whole list of its endpoints in version 2, and what differs beside what it replaces, such as
  `show_v2` in `handlers.rs` and `ProductResponseV2` in `response.rs`. Both versions call the same `ProductService`.
  Adding a field to an answer or a route is not breaking.
- A domain that must leave version 2 has a `routes_v2` without a route. `cargo orbel routes` names each entry whose version
  is not open.
- Deprecate an old version: `cargo orbel version deprecate --sunset=2027-07-01 1` writes `.deprecate(1, since, sunset)` in
  `src/bootstrap/app.rs`; its answers carry the headers `Deprecation` and `Sunset`. It goes on answering until you remove it.
  `.deprecation_link(1, "https://example.com/changes/v2")` links the page that explains its end.

# Documentation

- `cargo orbel openapi --output=openapi.json` writes the OpenAPI 3.1 document; with `APP_DEBUG=true`,
  http://localhost:8000/docs shows it and lets you try the routes.
- The types of a handler give the input and the output of its route, and `.summary("...")` names the operation. The doc
  comment of a field of an input or a response is its description in the document.
