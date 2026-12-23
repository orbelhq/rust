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

> **Warning:** Version 0.x is an alpha: its API may still change. It is not ready for production.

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
| `src/bootstrap/app.rs` | What every domain shares: the middlewares, the limit of each client, the migrations |
| `src/bootstrap/routes.rs` | The domains of each version, a line each, then the seeds |
| `src/<domain>.rs` | The files of a domain, and what the other domains use of it |
| `src/<domain>/routes.rs` | Its endpoints |
| `src/<domain>/handlers.rs` | What answers each of them |
| `src/<domain>/params.rs` | What a client may send, validated |
| `src/<domain>/response.rs` | The public JSON |
| `src/<domain>/service.rs` | The use cases |
| `src/<domain>/<model>.rs` | The model, with its rules |
| `tests/feature/` | HTTP tests, run without a server: `api.rs`, and a file per domain |
| `database/migrations/` | The SQL migrations of `orbel migrate` |
| `src/database/seeds/` | The rows of development of `orbel db seed`, a file per domain |
| `storage/` | The SQLite database, the cache and the uploaded files |
| `.env.example` | Configuration |
| `AGENTS.md`, `.ai/skills/` | Conventions and step-by-step recipes for you and your coding agent |

Two examples show a domain, each one with its migration and its tests. Copy one over the project to run it,
`cp -R examples/flat/. .`, or delete `examples/`:

- [`examples/flat`](examples/flat): the users, a file per role. It is the form that `cargo orbel make resource` writes.
- [`examples/layered`](examples/layered): the orders, whose rules are plain Rust, in `domain/`, `application/`,
  `infrastructure/` and `http/`. It also needs `cargo add uuid --features v4`.

## Adding a Resource

```bash
cargo orbel make resource Product name:string price:number
cargo orbel migrate
```

This writes the domain `src/products/`, its migration and its tests, and adds its routes to the last version of
`src/bootstrap/routes.rs`. A field is a `string`, `email`, `url`, `uuid`, `date`, `datetime`, `integer`, `number` or `boolean`.

When the API is designed first, `cargo orbel make api openapi.json` writes the same domain for each `POST /v1/products` of
its OpenAPI document, with the fields of its JSON body. It leaves the domains that exist alone, and says what it could not
write, and why.

## Commands

| Command | What it does |
| --- | --- |
| `cargo orbel make resource Product name:string price:number` | Create a domain, its migration and its tests |
| `cargo orbel migrate` | Apply the migrations not applied yet |
| `cargo orbel db seed` | Fill the tables with fake rows |
| `cargo orbel make api openapi.json` | Create the domains of an OpenAPI document |
| `cargo orbel routes` | List the routes |
| `cargo orbel check` | Run the checks and the tests, as CI does |
| `cargo orbel ai install` | Copy the skills of `.ai/skills` for your coding agent |
| `cargo xtask hooks` | Once: git runs the checks before each commit and push |

`cargo orbel` shows every command, and `--json` gives any of them an output that a program reads.

## The Database

The rows live in SQLite, in `storage/database.sqlite`. For PostgreSQL or MySQL, the code of the domains stays the same:
set `DATABASE_URL` in `.env`, and write the migrations in its SQL. Create a database for the tests too, on
the same server and with the name of yours followed by `_test`: `app_test` beside `app`. Each test erases it.

| Database | The column `id` |
| --- | --- |
| SQLite | `id INTEGER PRIMARY KEY AUTOINCREMENT` |
| PostgreSQL | `id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY` |
| MySQL | `id BIGINT AUTO_INCREMENT PRIMARY KEY` |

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
`.require_session()`. The skill [orbel-sessions](.ai/skills/orbel-sessions/SKILL.md) shows how. Keep
`APP_DEBUG=false` on a server, set `APP_HOSTS`, and run `orbel migrate` before each new version of the API. Each client may
send 60 requests a minute, as `src/bootstrap/app.rs` says. Behind a proxy, set `TRUSTED_PROXIES`: otherwise every client shares
the limit of the proxy address. `GET /health` answers while the API runs, and `GET /ready` answers `503` while its database is
down, for a load balancer.

## Documentation

The guide on [orbelhq.com](https://orbelhq.com) covers PHP and Go today; the one for Rust is not written yet. Until
then, the skills of [`.ai/skills/`](.ai/skills) explain each task, and the [README of the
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
