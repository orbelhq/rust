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

This is the starting point of a new API with [Orbel for Rust](https://github.com/orbelhq/rust-framework), an open source
framework for JSON APIs. Your code is organised by business domain: the example domain, `users`, shows the shape of one,
a façade and four layers. HTTP tests and a Docker setup come with it, so you can run your API and add your own domains
right away.

> **Warning:** Version 0.x is an alpha: its API may still change. It is not ready for production.

## Getting Started

You need Git and [rustup](https://rustup.rs), which installs the Rust version of `rust-toolchain.toml` by itself:

```bash
git clone https://github.com/orbelhq/rust my-api
cd my-api
cp .env.example .env
cargo run
```

Then try it:

```bash
curl -X POST localhost:8000/v1/users -H 'Content-Type: application/json' \
  -d '{"email": "ada@example.com", "name": "Ada"}'
curl localhost:8000/v1/users
curl -X POST localhost:8000/v1/users/1/deactivate
```

In debug, <http://localhost:8000/docs> shows every route and tries it. With Docker instead of Rust, `docker compose up`
serves the API on the same address, in production mode: without `/docs`, and with the settings of `compose.yaml`.

## Project Structure

| Path | What it holds |
| --- | --- |
| `src/main.rs` | The start of the API, with the settings of `.env` and the environment |
| `src/bin/orbel.rs` | The commands of the project |
| `src/routes/api.rs` | The API: the domains that each version serves, one line each, and its middlewares |
| `src/context.rs` | What the domains are built from: the settings and the storage |
| `src/database/seeds/` | The rows of each domain for development, a file for each |
| `database/migrations/` | The tables of the database |
| `src/users.rs` | The façade of the users: its routes, and what the other domains use |
| `src/users/interface.rs` | Their handlers and their public JSON; `interface/routes.rs` declares their endpoints |
| `src/users/application.rs` | Their inputs and their use cases, without HTTP |
| `src/users/domain.rs` | Their model and its rules |
| `src/users/infrastructure.rs` | The access to their table |
| `.ai/skills/` | How to do each task, for the coding agents |
| `tests/feature/` | The API as a client calls it, a file for each domain |

## Commands

| Command | What it does |
| --- | --- |
| `cargo run --bin orbel -- make resource Product name:string price:float` | Create a domain, with its routes and its test |
| `cargo run --bin orbel -- routes` | List the routes |
| `cargo run --bin orbel -- migrate status` | Tell which migrations are applied |
| `cargo run --bin orbel -- db seed` | Create 20 users |
| `cargo run --bin orbel -- ai install` | Copy the skills of `.ai/skills` for your coding agent |
| `cargo xtask hooks` | Once: git runs the checks before each commit and push |
| `cargo xtask check` | Run every check, as CI does |

`cargo run --bin orbel -- --help` lists the commands of the project.

## From JSON Files to a Database

The example domain, `src/users`, keeps its users in a JSON file, `storage/data/users.json`: enough to start. To
move them to a database, set `STORAGE_DRIVER=database` and `DATABASE_URL` in `.env`: the code stays the same. The API
applies the new files of `database/migrations` at each start. They are written for SQLite; the first one says what
changes on PostgreSQL and MySQL. The users of the JSON file are not copied.

## Finding a Bug

The API writes its log on the standard output. A line of your own is one macro of
[tracing](https://docs.rs/tracing), as in `src/users/interface.rs`:

```rust
tracing::info!(user.id, "user created");
```

Each line carries the id, the method and the path of its request. The id is also the `X-Request-Id` of the answer:
search the log for it to read all that the request did. An error of 500 or more is logged with its cause, and
`LOG_LEVEL=debug` in `.env` adds one line for each request and the SQL queries.

## Before Going Online

The routes of the users are open to anyone, and show their emails: protect them or remove them before you put
the API online. `GET /health` answers while the API runs, and `GET /ready` answers `503` while its database is down, for a load balancer.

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
