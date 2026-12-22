---
name: orbel-data
description: Store the data of an Orbel Rust API (JSON files or SQL, migrations, seeds). Use when moving to a database, writing a migration, a query or rows for development.
---

# Store data

The service of a domain keeps its model in a `Table<Product>`, made with `Table::new(storage)` in the infrastructure layer: `find(id)`,
`create(model)`, `update(id, |product| ...)`, `delete(id)`, and `select()` to read a page or the first row:

```rust
self.0.select().filter("name", query.name).sort_by(query.sort.map(Into::into)).paginate(paging).await?
```

A filter of `None` keeps every row. `.filter_range("price", 10.0..=20.0)` keeps the rows of a range: of numbers, or of
dates, such as those of a day. Instead of `paginate`, `.take(10)` reads the first rows without counting the others, and
`.count()` counts them. `find`, `update` and `first` answer `None` when there is no such row, `delete`
answers `false`. The impl of `Model`, in the same layer, names the table and gives the values of its columns.

| `.env` | Where rows live |
| --- | --- |
| `STORAGE_DRIVER=json` (default) | One JSON file for each table: `storage/data/products.json` |
| `STORAGE_DRIVER=database` | The table `products` of the database of `DATABASE_URL` |

The code is the same with both. A JSON file is written whole at each change, holds 8 MiB at most and serves one computer:
it is for a prototype or a small table. Move to a database before the API has many writes or a second server.

`DATABASE_URL` is `sqlite:storage/database.sqlite`,
`postgres://user:password@host:5432/name` or `mysql://user:password@host:3306/name`: no driver to add.

## Migrations

```bash
cargo run --bin orbel -- make migration create_products   # database/migrations/0002_create_products.sql, empty
cargo run --bin orbel -- migrate                          # applies the new files
cargo run --bin orbel -- migrate status                   # applied or pending
```

The API also applies them when it starts. A table has an integer `id` that the database numbers: the first migration
says how on each database. A migration already released is never edited: add one.

A project has one database, and its migrations are written in the SQL of that one. Choose it before the first release: the
binary holds the migrations, so another database takes new files and a new build. The tests that
use a database run the same migrations: give them the address of a server of that database too.

## Queries

For a query that `select()` cannot write, `Storage::Database(database)` holds the pool of sqlx, one variant for each
database: `Database::Sqlite(pool)`, `Database::Postgres(pool)`, `Database::MySql(pool)`. The text is a literal and the
values are bound, `?` on SQLite and MySQL, `$1` on PostgreSQL:

```rust
sqlx::query_as::<_, Product>("SELECT * FROM products WHERE price <= ? LIMIT 20").bind(highest).fetch_all(pool).await?
```

Paginate every list, and never query inside a loop over rows: read them with one `JOIN`. SQLite keeps the date of a model as
`2026-12-22T10:00:00.000000000Z`: bind that text to compare a date with its column.

## Several tables at once

A change of several tables that must happen whole is a transaction of sqlx, in the infrastructure layer. Every query goes
through it, never through a `Table`, which would wait for another connection:

```rust
let mut transaction = pool.begin().await?;
sqlx::query("UPDATE stocks SET count = count - ? WHERE product_id = ?").bind(count).bind(product).execute(&mut *transaction).await?;
sqlx::query("INSERT INTO orders (product_id, count) VALUES (?, ?)").bind(product).bind(count).execute(&mut *transaction).await?;
transaction.commit().await?;
```

An error before `commit` undoes it all. On SQLite, start with `pool.begin_with("BEGIN IMMEDIATE")` when it reads before it
writes. The `sqlx::Error` becomes a `StorageError` with `?`, so that a conflict answers `409` and a database that is down
`503`.

## Seeds

A domain has `pub(crate) async fn seed(products: &Products)` in `src/database/seeds/products.rs`, which `src/lib.rs`
declares. It creates its rows through the service, with the crate `fake` and a fixed seed, as
`src/database/seeds/users.rs` does. `seed` in `src/routes/api.rs` calls it, and
`cargo run --bin orbel -- db seed` runs it.
