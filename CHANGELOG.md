# Changelog

All notable changes to this project are documented in this file. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project follows
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- **Breaking:** Orbel finds the domains of `src/`, and serves the `routes` that each one exports. `src/bootstrap/routes.rs`
  is gone, and `src/bootstrap/app.rs` has a function `configure` for what the project adds. A project that exists follows
  the [upgrade guide](https://github.com/orbelhq/rust-framework/blob/main/UPGRADE.md).
- The skill `orbel-endpoint` publishes a product with `PUT /products/{id}/publication`, where its example had a verb in the
  path, and says that a path names a thing.

## [1.7.0] - 2026-12-27

### Changed

- The core moves to [1.7.0](https://github.com/orbelhq/rust-framework/releases/tag/v1.7.0), and the project and its image to
  Rust 1.98.1. With 1.97, a build could fail on macOS 27, with the error `mis-aligned LINKEDIT`. A project that exists
  follows the [upgrade guide](https://github.com/orbelhq/rust-framework/blob/1.x/UPGRADE.md).

## [1.6.1] - 2026-12-26

### Fixed

- The core moves to [1.6.1](https://github.com/orbelhq/rust-framework/releases/tag/v1.6.1): with SQLite, the writes wait in the
  order in which they came. Under many writes at once, one could wait for seconds behind those that came later, then
  answer `503`.

## [1.6.0] - 2026-12-26

### Changed

- The core moves to [1.6.0](https://github.com/orbelhq/rust-framework/releases/tag/v1.6.0), whose strict rules refuse the
  storage wherever a layer has none. The API runs as before; `cargo xtask check` may refuse code that it let through:
  [UPGRADE.md](https://github.com/orbelhq/rust-framework/blob/1.x/UPGRADE.md) says what to move.
- The rules and the skills say where the storage has no place, and that `http` calls a use case, never a port.

## [1.5.2] - 2026-12-25

### Changed

- The core moves to [1.5.2](https://github.com/orbelhq/rust-framework/releases/tag/v1.5.2). The API goes on, and stops on
  a `SIGTERM`, once nobody reads its log any more. A project changes nothing.

## [1.5.1] - 2026-12-25

### Changed

- The core moves to [1.5.1](https://github.com/orbelhq/rust-framework/releases/tag/v1.5.1). The API gives up on a database
  that froze 5 seconds after `DATABASE_TIMEOUT`, and answers `503`. A project changes nothing, unless it writes to MySQL
  for longer than that: see [UPGRADE.md](https://github.com/orbelhq/rust-framework/blob/1.x/UPGRADE.md).

## [1.5.0] - 2026-12-25

### Changed

- The core moves to [1.5.0](https://github.com/orbelhq/rust-framework/releases/tag/v1.5.0). In a project that exists, add
  `COLUMNS` under the `TABLE` of each model, with its columns but the id, so that a migration can add a column while the
  API runs: `const COLUMNS: &'static [&'static str] = &["email", "active"];`. The examples and the skills show it.

## [1.4.0] - 2026-12-24

### Added

- `.env.example` shows `DATABASE_READ_URL`, optional: a replica of the database, read only where the code asks for it.

### Changed

- The core moves to [1.4.0](https://github.com/orbelhq/rust-framework/releases/tag/v1.4.0), which can read a replica of the
  database. A project changes nothing.

## [1.3.0] - 2026-12-24

### Changed

- The core moves to [1.3.0](https://github.com/orbelhq/rust-framework/releases/tag/v1.3.0): sessions kept in a database
  answer `503` while it is down, and their expired rows are deleted every hour. On PostgreSQL, a migration that waits
  for 5 seconds for a table fails: run it again.

## [1.2.0] - 2026-12-24

### Added

- `DATABASE_TIMEOUT` in `.env.example`: 30 seconds for a statement in PostgreSQL or MySQL. Behind a PgBouncer, set it to
  `0`: [UPGRADE.md](https://github.com/orbelhq/rust-framework/blob/1.x/UPGRADE.md) of the core says why.

### Changed

- The core moves to [1.2.0](https://github.com/orbelhq/rust-framework/releases/tag/v1.2.0): slow statements, or a network
  that breaks, no longer hold every connection to the database.

## [1.1.0] - 2026-12-24

### Changed

- The core moves to [1.1.0](https://github.com/orbelhq/rust-framework/releases/tag/v1.1.0), which brings
  `orbel make seed` and `orbel db reset`.
- The seeds concern the database, not the routes: `src/bootstrap/app.rs` declares them, `.seeds(seeds::users)`. A
  project that declares them in `src/bootstrap/routes.rs` still works.
- The rules say how a domain calls one in layers: through its service, `service.rs`, which that domain has only when
  another one calls it. In layers, the call is in an adapter, behind a port.

### Fixed

- Dependabot reads `Cargo.toml` again: `orbel` and `orbel-console` are written in `[dependencies]`, no longer in
  `[workspace.dependencies]`.
- The skill `orbel-versioning` puts a second version in a module of its own, `products_v2`: `orbel check` refuses the
  `routes_v2` that it named.

## [1.0.0] - 2026-12-23

With `orbel` 1.0.0, the first stable version: no version 1.x breaks the code of a project. The code does not change since
0.1.0-alpha.10. `1.x` is the default branch.

## [0.1.0-alpha.10] - 2026-12-23

With `orbel` 0.1.0-alpha.10.

### Changed

- **Breaking:** the migrations are in `src/database/migrations/`, beside the seeds: one folder holds the database. A
  project made before moves its files: see the
  [upgrade guide](https://github.com/orbelhq/rust-framework/blob/0.x/UPGRADE.md).

## [0.1.0-alpha.9] - 2026-12-23

With `orbel` 0.1.0-alpha.9. The code of a project does not change.

### Changed

- `AGENTS.md` says which macros the check reads.

## [0.1.0-alpha.8] - 2026-12-23

With `orbel` 0.1.0-alpha.8.

### Changed

- `clippy.toml` leaves the lines and the parameters of a function to the strict rules, which do not count the extractors
  of a handler. The handler `update` of the flat example takes each of its extractors as an argument of its own.

## [0.1.0-alpha.7] - 2026-12-23

The example of the skeleton is written another way, with `orbel` 0.1.0-alpha.7. The [upgrade
guide](https://github.com/orbelhq/rust-framework/blob/0.x/UPGRADE.md) gives the replacement of each name, setting and
command.

### Changed

- **Breaking:** the domain `users` is a flat folder with a file per role: `routes.rs`, `handlers.rs`, `params.rs`,
  `response.rs`, `service.rs` and `user.rs`. The façade and the four layers are gone, and `src/context.rs` too.
- **Breaking:** the users live in SQLite, in `storage/database.sqlite`: run `cargo orbel migrate` before the first
  start. `DATABASE_URL` names PostgreSQL or MySQL, a feature each, `postgres` and `mysql`, that `orbel` and
  `orbel-console` need in `Cargo.toml`. The skeleton also names `docs` and, for the command line, `mcp`.
- **Breaking:** `POST /v1/users/{id}/deactivate` answers the user, no longer `204`.
- The email of a user is kept in lowercase: `Ada@Example.com` and `ada@example.com` are one user.
- **Breaking:** a new project starts empty: `cargo orbel make resource` writes its first domain. The users are in
  `examples/flat/`, and `examples/layered/` shows the orders, a domain in layers whose rules are plain Rust and
  refuse with an error of their own, `OrderError`.
- **Breaking:** `src/bootstrap/app.rs`, the middlewares and the migrations, and `src/bootstrap/routes.rs`, one line per
  domain in each version and the seeds, replace `src/routes/api.rs`.
- `cargo orbel` runs a command of the project: `cargo orbel routes`.
- `compose.yaml` applies the migrations in a service that ends before the API starts, and the image holds the command
  `orbel`.

### Added

- `READ_HEADER_TIMEOUT`, `READ_TIMEOUT`, `WRITE_TIMEOUT` and `SHUTDOWN_TIMEOUT` in `.env.example`.
- `README.md` is the guide of Rust: the two forms of a domain, the versions of a resource, the retries, the features.
- `ACCESS_LOG_LEVEL` in `.env.example`: the level of the line that each request writes in the log.
- `IDEMPOTENCY_LIFETIME` in `.env.example`: how long a route with `.idempotent()` keeps an answer.

### Removed

- **Breaking:** `STORAGE_DRIVER`, `STORAGE_PATH`, `SESSION_PATH`, and the crates `fake`, `strum`, `thiserror`,
  `tracing` and `tracing-subscriber`, which an empty project does not need. `examples/layered/`
  adds `thiserror` and `uuid`.

## [0.1.0-alpha.5] - 2026-12-22

### Added

- `POST /v1/users/{id}/deactivate` deactivates a user, once: the second time answers `409`. It shows where a business
  rule goes: `User::deactivate` in `src/users/domain.rs`, which knows nothing of HTTP, run in the write by the use case.
  `UserResponse` has a field `active`, which a client cannot send. The table `users` has a new column: in a project made
  before, add a migration, `ALTER TABLE users ADD COLUMN active BOOLEAN NOT NULL DEFAULT TRUE`, or delete
  `storage/data/users.json`.

### Changed

- The refusals of the users are a `UserRefusal`, in the domain layer. `interface` gives each its status.
- Requires `orbel` 0.1.0-alpha.5, whose `Table::try_update` and `Table::try_delete` replace `update_if` and `delete_if`.

## [0.1.0-alpha.4] - 2026-12-22

### Added

- `.ai/skills/orbel-response` and `.ai/skills/orbel-middleware`: what an endpoint returns, and what runs around the
  requests.
- The section of a version in this file becomes the notes of its GitHub release.
- The skills tell how to change several tables in one transaction, how to keep a date and an amount, what each
  `StorageError` means, and how to sign in without telling who has an account.

### Changed

- `src/routes/api.rs` builds the API and lists the domains that each version serves, one line each: it takes the place
  of `src/routes.rs` and `src/routes/v1.rs`. The endpoints of the users are in `src/users/interface/routes.rs`, and
  their façade gives them.
- A domain is built from the `Context` of `src/context.rs`, which holds the settings and the storage.
- The rows of a domain for `db seed` are in `src/database/seeds/`, a file for each.
- Every test of the API is in `tests/feature/`, a file for each domain.
- `Ada@example.com` and `ada@example.com` are one user: an email is kept in lower case.
- `docker compose up` runs the API in production mode, with the settings of `compose.yaml`: it read `.env`, which is for
  development, and could show the cause of an error to anyone. The build of the image keeps the crates that it has
  downloaded.
- The check that a pull request holds one commit is in `parity.yml`, which only the skeleton keeps: a project no longer
  has it.
- Requires `orbel` 0.1.0-alpha.4: a value that another row has is `StorageError::Duplicate`, not `Conflict`, a field
  that `Model::values` forgets is refused, `cargo xtask check` closes the ways around its rules, and only
  `infrastructure` names `sqlx`. There was no skeleton 0.1.0-alpha.3.

## [0.1.0-alpha.2] - 2026-12-22

### Added

- `AGENTS.md` has a section `Security`: what a coding agent never does with the secrets, the data and the protections of
  the project. The skill `orbel-sessions` keeps an id and a name in the session, not the account.
- Git ignores every `.env` file, such as `.env.production`, except `.env.example`; Docker leaves them all out.
- `GET /ready` answers `503` while the database is down, for a load balancer.
- `tracing`, to log from your code: `tracing::info!(user.id, "user created")` when a user is created. `README.md` tells
  how to find a bug with the log, `AGENTS.md` how to write a line.
- The API itself: `cargo run` serves the example domain `users` under `/v1`, with its façade and its four layers
  (`interface`, `application`, `domain`, `infrastructure`), validation, pages, preconditions, users kept in JSON files
  or, by `STORAGE_DRIVER`, in a database with its migrations, a limit of 60 requests a minute for each client, and the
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
