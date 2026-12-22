# Orbel API for Rust

The starting point of a JSON API built with Orbel for Rust. The core lives in
[orbelhq/rust-framework](https://github.com/orbelhq/rust-framework). Version 0.x is under development: the API may
change.

## Getting Started

You need Git and [rustup](https://rustup.rs), which installs the Rust version of `rust-toolchain.toml` by itself:

```bash
git clone --branch 0.x https://github.com/orbelhq/rust my-api
cd my-api
cp .env.example .env
cargo run
```

Then try it:

```bash
curl -X POST localhost:8000/v1/users -H 'Content-Type: application/json' \
  -d '{"email": "ada@example.com", "name": "Ada"}'
curl localhost:8000/v1/users
```

In debug, <http://localhost:8000/docs> shows every route and tries it.

`cargo run --bin orbel -- --help` lists the commands of the project: `db seed` creates 20 users, `routes` lists the
routes, `migrate status` tells which migrations are applied, and `make resource Product name:string price:float` writes a
new domain with its routes and its test. `ai install` copies the skills of `.ai/skills` for your coding agent, and
`.mcp.json` gives it the routes of the API.

The example domain, `src/users`, keeps its users in a JSON file, `storage/data/users.json`: enough to prototype. To
move them to a database, set `STORAGE_DRIVER=database` and `DATABASE_URL` in `.env`: the code stays the same. The API
applies the new files of `database/migrations` at each start. They are written for SQLite; the first one says what
changes on PostgreSQL and MySQL. The users of the JSON file are not copied.

The routes of the users are open to anyone: protect them or remove them before you put the API online. `GET /health`
answers while the API runs, and `GET /ready` answers `503` while its database is down, for a load balancer.

With Docker instead of Rust, `docker compose up` serves the API on the same address.

## Finding a Bug

The API writes its log on the standard output. A line of your own is one macro of
[tracing](https://docs.rs/tracing), as in `src/users/interface.rs`:

```rust
tracing::info!(user.id, "user created");
```

Each line carries the id, the method and the path of its request. The id is also the `X-Request-Id` of the answer: search
the log for it to read all that the request did. An error of 500 or more is logged with its cause, and `LOG_LEVEL=debug`
in `.env` adds one line for each request and the SQL queries.

## Where Things Are

| Path | Holds |
| --- | --- |
| `src/main.rs` | The start of the API, with the settings of `.env` and the environment |
| `src/bin/orbel.rs` | The commands of the project |
| `src/routes.rs` | The versions of the API, its middlewares, its storage and its seed |
| `src/routes/v1.rs` | Every route of version 1, a function for each domain |
| `database/migrations/` | The tables of the database |
| `src/users.rs` | The façade of the users: what the routes and the other domains use |
| `src/users/interface.rs` | The handlers of their routes and their public JSON |
| `src/users/application.rs` | Their inputs and their use cases, without HTTP |
| `src/users/application/seed.rs` | Their rows for development |
| `src/users/domain.rs` | Their model |
| `src/users/infrastructure.rs` | The access to their table |
| `.ai/skills/` | How to do each task, for the coding agents |
| `tests/feature/` | The API as a client calls it, a file for each domain |

## Verifying

```bash
cargo xtask hooks   # once: git runs the checks before each commit and push
cargo xtask check   # everything, as CI runs it
```

Rules for contributors and coding agents: [AGENTS.md](AGENTS.md).

## License

MIT, see [LICENSE](LICENSE).
