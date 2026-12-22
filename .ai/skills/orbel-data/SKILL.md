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
says how on each database. A migration already released is never edited: add one. A field added to a model also needs
`#[serde(default)]` when a JSON file already holds some.

A project has one database, and its migrations are written in the SQL of that one. Choose it before the first release: the
binary holds the migrations, so another database takes new files and a new build. The tests that
use a database run the same migrations: give them the address of a server of that database too.

## Queries

For a query that `select()` cannot write, `Storage::Database(database)` holds the pool of sqlx, one variant for each
database: `Database::Sqlite(pool)`, `Database::Postgres(pool)`, `Database::MySql(pool)`. The text is a literal and the
values are bound, `?` on SQLite and MySQL, `$1` on PostgreSQL. It goes in `infrastructure`, the only layer that names `sqlx`:

```rust
sqlx::query_as::<_, Product>("SELECT * FROM products WHERE price <= ? LIMIT 20").bind(highest).fetch_all(pool).await?
```

`select()` has no join, no `OR` and no search in a text: such a list is a query of its own.

Paginate every list, and never query inside a loop over rows: read them with one `JOIN`. SQLite keeps the date of a model as
`2026-12-22T10:00:00.000000000Z`: bind that text to compare a date with its column.

## Several tables at once

A change of several tables that must happen whole is a transaction, in the use case of a service that holds the `Storage`.
The code is the same with JSON files and with a database:

```rust
let transaction = self.storage.begin().await?;
let product = transaction.table::<Product>().try_update(id, Product::take_one).await??;
let product = product.ok_or(OrderError::MissingProduct(id))?;
let order = transaction.table().create(Order { id: 0, product_id: product.id }).await?;
transaction.commit().await?;
```

An error, or a transaction that is dropped before `commit`, stores nothing. A transaction is the only code that opens the
table of another domain, whose façade exports `Product` and `ProductRefusal` for it. `take_one` is a rule of
`src/products/domain.rs`, on the model that it protects, and its refusal knows nothing of HTTP:

```rust
pub(crate) const fn take_one(&mut self) -> Result<(), ProductRefusal> {
    if self.stock == 0 {
        return Err(ProductRefusal::OutOfStock);
    }

    self.stock -= 1;
    Ok(())
}
```

The first `?` is an error of the storage, the second one the refusal of the rule: `OrderError` has a `From` for each. A
refusal alone does not end the transaction, but the `?` that returns it does.

No other change comes between the rule and the write, whereas a model read with `find` can change before the commit. Keep
the transaction short, and use only its own tables until its end: another one may wait for it, then answer `503`. The commit
of JSON files is not atomic for a crash, that of a database is.

For a query of your own in a transaction, use that of sqlx, `pool.begin()`, and send every query through it.

## Errors

| `StorageError` | Cause | Answer |
| --- | --- | --- |
| `Duplicate` | Another row has the value of a `UNIQUE` column | `409`, or a `422` on the field, as `EmailTaken` |
| `Reference` | A foreign key: another row names the one to delete, or no row has the id | `409` |
| `Full` | The table is over 8 MiB, or the disk is full | `507` |
| `Unavailable` | The database is down, or a transaction keeps the tables too long | `503` |

JSON files have no foreign key: the service that deletes a row deletes, or refuses to leave, those that name it.

## Dates and amounts

A moment is an `OffsetDateTime` of the crate `time`: `cargo add time --features serde-well-known`, and the feature `time` of
`sqlx`. The model and the inputs write it in RFC 3339, and the response shows the same:

```rust
#[serde(with = "time::serde::rfc3339")]
#[schemars(with = "String", extend("format" = "date-time"))]
ordered_at: OffsetDateTime,
```

The model has no `JsonSchema`, so it takes the first line only. An amount of money is an `i64` in its smallest unit, such as cents: an `f64` rounds.

## Seeds

A domain has `pub(crate) async fn seed(products: &Products)` in `src/database/seeds/products.rs`, which `src/lib.rs`
declares. It creates its rows through the service, with the crate `fake` and a fixed seed, as
`src/database/seeds/users.rs` does. `seed` in `src/routes/api.rs` calls it, and
`cargo run --bin orbel -- db seed` runs it.
