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

In debug, <http://localhost:8000/openapi.json> describes every route.

The example domain, `src/users`, keeps its users in SQLite, in the file of `DATABASE_URL`. The API creates it at the
first start, and applies the new files of `migrations/` at each start.

## Where Things Are

| Path | Holds |
| --- | --- |
| `src/main.rs` | The start of the API, with the settings of `.env` and the environment |
| `src/routes.rs` | The versions of the API and its middlewares |
| `src/database.rs`, `migrations/` | The pool of connections, and the tables |
| `src/users/application.rs` | The model of the users, their inputs and their use cases, without HTTP |
| `src/users/interface.rs` | Their routes, handlers and public JSON |
| `tests/` | The API as a client calls it |

## Verifying

```bash
cargo xtask hooks   # once: git runs the checks before each commit and push
cargo xtask check   # everything, as CI runs it
```

Rules for contributors and coding agents: [AGENTS.md](AGENTS.md).

## License

MIT, see [LICENSE](LICENSE).
