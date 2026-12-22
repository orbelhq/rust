# Changelog

All notable changes to this project are documented in this file. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project follows
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- `.ai/skills/orbel-response` and `.ai/skills/orbel-middleware`: what an endpoint returns, and what runs around the requests.
- The section of a version in this file becomes the notes of its GitHub release.

### Changed

- `src/routes/api.rs` builds the API and lists the domains that each version serves, one line each: it takes the place of
  `src/routes.rs` and `src/routes/v1.rs`. The endpoints of the users are in `src/users/interface/routes.rs`, and their
  façade gives them.
- A domain is built from the `Context` of `src/context.rs`, which holds the settings and the storage.
- The rows of a domain for `db seed` are in `src/database/seeds/`, a file for each.
- Every test of the API is in `tests/feature/`, a file for each domain.
- Requires `orbel` 0.1.0-alpha.3: a value that another row has is `StorageError::Duplicate`, not `Conflict`.

## [0.1.0-alpha.2] - 2026-12-22

### Added

- `AGENTS.md` has a section `Security`: what a coding agent never does with the secrets, the data and the protections of
  the project. The skill `orbel-sessions` keeps an id and a name in the session, not the account.
- Git ignores every `.env` file, such as `.env.production`, except `.env.example`; Docker leaves them all out.
- `GET /ready` answers `503` while the database is down, for a load balancer.
- `tracing`, to log from your code: `tracing::info!(user.id, "user created")` when a user is created. `README.md` tells
  how to find a bug with the log, `AGENTS.md` how to write a line.
- The API itself: `cargo run` serves the example domain `users` under `/v1`, with its façade and
  its four layers (`interface`, `application`, `domain`, `infrastructure`), validation, pages,
  preconditions, users kept in JSON files or, by `STORAGE_DRIVER`, in a database with its migrations, a limit of 60 requests a minute for each client, and the
  settings of `.env`.
- The `orbel` command of the project, `cargo run --bin orbel -- routes`: its routes, its migrations, its cache, and 20
  users with `db seed`.
- The Orbel core from crates.io, `0.1.0-alpha.2`, whose sessions several servers can share: skill `orbel-sessions`.
- `.mcp.json` (`orbel mcp`) and the skills of `.ai/skills`, copied for the coding agents by `orbel ai install`:
  `orbel-domain`, `orbel-endpoint`, `orbel-validation`, `orbel-data`, `orbel-testing`, `orbel-sessions`, `orbel-mcp`,
  `orbel-versioning`.
- `GET /docs` in debug, a page that shows the routes and tries them, and answers in gzip.
- One file of routes for each version, `src/routes/v1.rs`, with a function for each domain, and `docker compose up`,
  whose image is built with the Rust of `rust-toolchain.toml` and holds no upload and no SQLite file.
- The OpenAPI document of the API, on `/openapi.json` in debug, named by `APP_NAME` and `APP_VERSION`, with the
  `.summary()` of each route.
- An Orbel core on Axum and tower: a handler takes the service with `State`, and a middleware is a layer.
- Inputs read by serde, with the rules of `schemars`: `#[derive(Deserialize, JsonSchema)]`.
- An Orbel core that can offer a route to AI agents on `POST /mcp`, with `.mcp()`: none is offered yet.
- Crate `app` and `cargo xtask`, which runs `orbel-check` from the Orbel core at a pinned
  version: rustfmt, strict rules, clippy, rustdoc, tests with 100 % line coverage, doctests and cargo audit; the
  same command in the git hooks and in CI.

### Changed

- The routes of a domain are in its façade, `src/users.rs`, and `src/routes/v1.rs` is the list of the domains.
- `If-Match` is checked in the write: two clients never undo each other. A taken email is refused by the table alone,
  also when two requests take it at once, with a `422` on the field.
- The log has no colours when it goes to a file or a collector.
- The binaries of development and of the tests hold the lines of the code only, and take much less room.
