<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/art/orbel-logotype-reverse.svg">
    <img src=".github/art/orbel-logotype.svg" alt="Orbel" width="260">
  </picture>
</p>

<p align="center"><strong>Production APIs, domain by domain.</strong></p>

<p align="center">
  <a href="https://github.com/orbelhq/rust/actions/workflows/ci.yml"><img src="https://github.com/orbelhq/rust/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="License"></a>
</p>

## About Orbel

This is the starting point of a new API with [Orbel for Rust](https://github.com/orbelhq/rust-framework), an open
source framework for JSON APIs, organised by business domain. It starts empty, with its tests and a Docker setup:
`cargo orbel make resource` writes your first domain, and [`examples/`](examples) shows two.

## Getting Started

You need Git and [rustup](https://rustup.rs), which installs the Rust version of `rust-toolchain.toml` by itself:

```bash
git clone https://github.com/orbelhq/rust my-api
cd my-api
cp .env.example .env
cargo orbel make resource Product name:string price:number
cargo orbel migrate   # the tables, in SQLite
cargo run             # or cargo orbel up, with Docker, which does both
```

Then try it:

```bash
curl localhost:8000/v1/products -H 'Content-Type: application/json' -d '{"name": "Lamp", "price": 35.5}'
curl 'localhost:8000/v1/products?sort=-id'
```

In debug, <http://localhost:8000/docs> shows every route and tries it. With Docker instead of Rust, `docker compose up`
applies the migrations, then serves the API on the same address, in production mode: without `/docs`, and with the
settings of `compose.yaml`.

## Project Structure

| Path | What it holds |
| --- | --- |
| `src/main.rs` | The start of the API, with the settings of `.env` and the environment |
| `src/bin/orbel.rs` | The commands of the project |
| `src/lib.rs` | The modules of the domains, that Orbel finds and serves |
| `src/bootstrap/app.rs` | What the project adds to Orbel: the middlewares, the limit of each client, the migrations, the seeds, the versions |
| `src/<domain>.rs` | The files of a domain, its routes, and what the other domains use of it |
| `src/<domain>/routes.rs` | Its endpoints |
| `src/<domain>/handlers.rs` | What answers each of them |
| `src/<domain>/params.rs` | What a client may send, validated |
| `src/<domain>/response.rs` | The public JSON |
| `src/<domain>/service.rs` | The use cases |
| `src/<domain>/<model>.rs` | The model, with its rules |
| `tests/feature/` | HTTP tests, run without a server: `api.rs`, and a file per domain |
| `src/database/migrations/` | The SQL migrations of `orbel migrate` |
| `src/database/seeds/` | The rows of development of `orbel db seed`, a file per domain |
| `storage/` | The SQLite database, the cache and the uploaded files |
| `.env.example` | Configuration |
| `build.rs` | Builds the API again when a migration is added |
| `AGENTS.md`, `.ai/skills/` | Conventions and step-by-step recipes for you and your coding agent |

## The Two Forms of a Domain

Two examples show a domain, each one with its migration and its tests. Copy one over the project to run it,
`cp -R examples/flat/. .`, or delete `examples/`. Both forms live side by side in a project.

**Flat, by default.** [`examples/flat`](examples/flat) holds the users, a file per role: it is what
`cargo orbel make resource` writes. The model refuses with a `StoreError`, which the API answers with `409`:

```rust
// src/users/user.rs
pub(crate) fn deactivate(&mut self) -> Result<(), StoreError> {
    if !self.active {
        return Err(StoreError::refused("The user is already deactivated."));
    }

    self.active = false;
    Ok(())
}

// src/users/service.rs: of two requests at once, the second reads what the first stored
Ok(self.table.change(id, User::deactivate).await?)
```

**In layers, when its rules weigh more than its storage.** [`examples/layered`](examples/layered) holds the orders. It
also needs `cargo add uuid thiserror --features uuid/v4`. Its `domain/` imports nothing of Orbel, and `cargo xtask
check` keeps it so. Its errors are its own; `thiserror` writes their text, and is the only crate that this layer may
use, since it leaves nothing in the program but the code of the standard traits:

```rust
// src/orders/domain/error.rs
#[derive(Debug, thiserror::Error)]
pub(crate) enum OrderError {
    #[error("The order has changed since you read it.")]
    Stale,
    // ...
}
```

| Layer | Holds |
| --- | --- |
| `domain/` | The order and its rules, its errors, and the port `Orders`, a trait |
| `application/` | A function for each use case, `pay_order`, that receives the port |
| `infrastructure/` | `SqlOrders`, the port on a table. `Table::change` gives back the error of the rule as the domain wrote it, `Changed::Refused(OrderError::Stale)` |
| `http/` | The routes, the handlers, the params, the response |
| `module.rs` | `routes(app)`, which binds the port to the table, and `impl From<OrderError> for Problem`, whose `match` does not compile without a status for each error |

## Versions of a Resource and Retries

A client that changes something sends `If-Match` with the `ETag` that it read. In a flat domain, the table compares
while it holds the row: `service.update(id, params, precondition.on(UserResponse::from))`. In layers, the handler reads
the version, and the domain compares it and refuses with its own error:

```rust
post("/orders/{id}/pay", handlers::pay::<O>).require_precondition(), // 428 without If-Match

pay_order(&orders, &id, precondition.expected()?).await?             // an Option<i64>, the version that the client read
```

A handler that takes a `Precondition` and compares nothing never answers a success to an `If-Match`: it is a logged
`500`.

A `POST` that a client sends twice runs once when its route says `.idempotent()`: the same `Idempotency-Key` gets the
first answer. The answers are kept in a table that the project creates first. Without it, the API refuses to start; if
it goes while the API runs, `GET /ready` answers `503`:

```bash
cargo orbel make migration idempotency
cargo orbel migrate
```

## Adding a Resource

```bash
cargo orbel make resource Product name:string price:number
cargo orbel migrate
```

This writes the domain `src/products/`, its migration and its tests, and Orbel serves it under `/v1`: nothing else lists
it. A field is a `string`, `email`, `url`, `uuid`, `date`, `datetime`, `integer`, `number` or
`boolean`.

When the API is designed first, `cargo orbel make api openapi.json` writes the same domain for each `POST /v1/products`
of its OpenAPI document, with the fields of its JSON body. It leaves the domains that exist alone, and says what it
could not write, and why.

## Commands

| Command | What it does |
| --- | --- |
| `cargo orbel make resource Product name:string price:number` | Create a domain, its migration and its tests |
| `cargo orbel migrate` | Apply the migrations not applied yet |
| `cargo orbel make seed orders` | Create a file of fake rows, and the line that runs it |
| `cargo orbel db seed` | Fill the tables with fake rows |
| `cargo orbel db reset` | Erase the whole database, then apply the migrations again, on a development machine only |
| `cargo orbel make api openapi.json` | Create the domains of an OpenAPI document |
| `cargo orbel routes` | List the routes |
| `cargo orbel check` | Run the checks and the tests, as CI does |
| `cargo orbel ai install` | Copy the skills of `.ai/skills` for your coding agent |
| `cargo xtask hooks` | Once: git runs the checks before each commit and push |

`cargo orbel` shows every command, and `--json` gives any of them an output that a program reads.

## The Database

The rows live in SQLite, in `storage/database.sqlite`. The migrations are SQL files, which `sqlx::migrate!` puts in the
binary when it compiles `src/bootstrap/app.rs`. Cargo does not know that this file reads them: `build.rs` tells it, so
that a new migration is never left out of a build. Keep it.

For PostgreSQL or MySQL, the code of the domains stays the same:

1. In `Cargo.toml`, add the feature `postgres` or `mysql` to `orbel` and to `orbel-console`. SQLite stays, for the test
   of `tests/feature/api.rs` that starts the program on a database of its own.
2. Set `DATABASE_URL` in `.env`, and write the migrations in its SQL.
3. Create a database for the tests, on the same server and with the name of yours followed by `_test`: `app_test` beside
   `app`. Each test erases it.

| Database | The column `id` |
| --- | --- |
| SQLite | `id INTEGER PRIMARY KEY AUTOINCREMENT` |
| PostgreSQL | `id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY` |
| MySQL | `id BIGINT AUTO_INCREMENT PRIMARY KEY` |

SQLite has one writer at a time, and a route with `.idempotent()` holds it while its handler runs: call no slow service
there, or move to a server.

## Features

A build holds what the project names in `Cargo.toml`:

| Feature | Crates | What it adds |
| --- | --- | --- |
| `sqlite` | `orbel`, `orbel-console` | SQLite, by default |
| `postgres`, `mysql` | `orbel`, `orbel-console` | The database of this name |
| `docs` | `orbel` | `GET /docs`, in debug. The skeleton enables it |
| `mcp` | `orbel` | `.mcp()` on a route, and `POST /mcp` for AI agents |
| `mcp` | `orbel-console` | `cargo orbel mcp`, for your coding agent. The skeleton enables it |

## Finding a Bug

The API writes its log on the standard output. A line of your own is one macro of [tracing](https://docs.rs/tracing),
after `cargo add tracing`:

```rust
tracing::info!(user.id, "user created");
```

Each line carries the id, the method and the path of its request. The id is also the `X-Request-Id` of the answer:
search the log for it to read all that the request did. An error of 500 or more is logged with its cause, and
`LOG_LEVEL=debug` in `.env` adds one line for each request and the SQL queries.

## Before Going Online

The routes that `cargo orbel make resource` writes are open to anyone: protect those that change data with
`.require_session()`. The skill [orbel-sessions](.ai/skills/orbel-sessions/SKILL.md) shows how. Keep `APP_DEBUG=false`
on a server, set `APP_HOSTS`, and run `orbel migrate` before each new version of the API. Each client may send 60
requests a minute, as `src/bootstrap/app.rs` says. Behind a proxy, set `TRUSTED_PROXIES`: otherwise every client shares
the limit of the proxy address. `GET /health` answers while the API runs, and `GET /ready` answers `503` while its
database is down, for a load balancer. It stays at `200`, with `"database":"read_only"`, while the database only reads.
When the API stops, the requests in flight get `SHUTDOWN_TIMEOUT` seconds, 10 by default: give the orchestrator a little
more. `WRITE_TIMEOUT`, 60 seconds, stops a handler that takes too long, with a `503`: answer `Accepted` for work that
lasts longer.

## Documentation

This page is the guide of Rust until [orbelhq.com](https://orbelhq.com) has one. The skills of
[`.ai/skills/`](.ai/skills) explain each task, and the [README of the
core](https://github.com/orbelhq/rust-framework#readme) lists its features.

## Contributing

Thank you for considering contributing to Orbel! Read the [contribution guide](CONTRIBUTING.md). Questions, bugs and
ideas go to the [issues of php-framework](https://github.com/orbelhq/php-framework/issues), whatever the language.

## Code of Conduct

To keep the Orbel community welcoming to all, please read and respect the
[Code of Conduct](https://github.com/orbelhq/.github/blob/main/CODE_OF_CONDUCT.md).

## Security Vulnerabilities

Please do not open a public issue for a security problem: follow the
[security policy](https://github.com/orbelhq/rust-framework/security/policy).

## License

Orbel is open source software licensed under the [MIT license](LICENSE).
