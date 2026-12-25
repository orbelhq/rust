---
name: orbel-data
description: Store the data of an Orbel Rust API (SQLite, PostgreSQL or MySQL, migrations, seeds). Use when writing a migration, a query, a business rule or rows for development.
---

# Store data

The service of a domain opens its table: `Table::new(storage)`, a `Table<Product>`.

| Call | What it does |
| --- | --- |
| `select().filter("name", params.name).sort_by(params.sort.as_deref()).paginate(paging)` | A page of the rows with equal values: `None` leaves a filter out |
| `select()...first()` | The first row, or `None` |
| `find(id)`, `find_many(ids)` | One row, by its id; the rows of several ids, by id, in one query |
| `create(model)` | Adds a row, and gives it with its id |
| `change(id, rule)` | Reads, decides and writes in one step |
| `delete(id, check)` | Removes a row, once the check accepts it |

An unknown id is a `StoreError::NotFound`, answered with `404`. The model derives `sqlx::FromRow`, and its `Model` names
the table and, in `COLUMNS`, each column but the id, and gives its id and the value of these columns. Without `COLUMNS`,
the model reads every column, and a migration that adds one while the API runs makes some requests fail. An `i64` is
numbered by the database; with `type Id = String`, the domain gives the id, such as a UUID. A `UNIQUE` constraint of the
migration answers `422` on its field when the value is taken.

A business rule is a method of the model, in `<model>.rs`. It changes the model, or refuses, answered with `409`:

```rust
pub(crate) fn deactivate(&mut self) -> Result<(), StoreError> {
    if !self.active {
        return Err(StoreError::refused("The user is already deactivated."));
    }

    self.active = false;
    Ok(())
}
```

The service calls `self.table.change(id, User::deactivate)`: of two requests at once, the second gets what the first
stored, whereas a model read with `find` can change before the write.

`DATABASE_URL` is `sqlite:storage/database.sqlite` by default, `postgres://user:password@host:5432/name` or
`mysql://user:password@host:3306/name`. A server needs the feature `postgres` or `mysql` of `orbel` and
`orbel-console`, in `Cargo.toml`.

## Migrations

```bash
cargo orbel make migration create_products   # src/database/migrations/0002_create_products.sql
cargo orbel migrate                          # applies the new files, in order
cargo orbel migrate status                   # applied or pending
```

Write the SQL of your database, with an integer `id` that it gives itself. An applied migration is never edited, as sqlx
refuses to go on: add one. The binary holds them: build it again after a change. The tests apply them too.

- A constraint on several columns has a name, `CONSTRAINT one_seat_each UNIQUE (event_id, seat)`: it answers `409`.
- In a `CREATE TABLE`, a foreign key is a line of its own, `FOREIGN KEY (user_id) REFERENCES users (id)`: MySQL ignores
  a `REFERENCES` written after a column. A row that another one names is not deleted: `409`.

## Queries

A query that `select()` cannot write goes in the service, through the pool of sqlx: `storage.pool()?` is a
`Pool::Sqlite`, a `Pool::Postgres` or a `Pool::MySql`. The text is a literal and the values are bound, `?` on SQLite and
MySQL, `$1` on PostgreSQL:

```rust
let sql = "SELECT id, name, price FROM products WHERE price <= ? LIMIT 20";

sqlx::query_as::<_, Product>(sql).bind(highest).fetch_all(pool).await
```

Name the columns that you read, never `*`, for the same reason. Paginate every list, and never query inside a loop: read
the rows with one `JOIN`.

## Several tables at once

Changes that hold together are a transaction. The services take a storage: build them on that of the transaction.

```rust
let transaction = self.storage.begin().await?;
let product = ProductService::new(transaction.storage()).take_one(params.product_id).await?;
let order = Table::new(transaction.storage()).create(Order { id: 0, product_id: product.id }).await?;
transaction.commit().await?;
```

An error, or a transaction dropped before `commit`, stores nothing. Keep it short, and use only its own storage until
its end: another one may wait for it, then answer `503`. For a query of your own in a transaction, use that of sqlx,
`pool.begin()`, and send every query through it.

## Dates and amounts

A moment is an `orbel::DateTime`, in RFC 3339 in the JSON: `DateTime::now()`. A day is a `String` with
`#[schemars(extend("format" = "date"))]`. An amount of money is an `i64` in its smallest unit, such as cents: an `f64`
rounds.

## Seeds

`cargo orbel make seed products` writes `src/database/seeds/products.rs`, declares its module in `src/lib.rs` and adds
`.seeds(seeds::products)` in `src/bootstrap/app.rs`. It creates fake rows through the service, with
`seeder.add("products", 20, ...)`. A seed comes after those whose rows it names.
`examples/flat/src/database/seeds/users.rs` is an example. The fake values are `name()`, `email()`, `word()`,
`sentence(6)`, `number(1, 100)`, `boolean()`, `date()` and `pick(&["draft", "published"])`. `cargo orbel db seed` runs
them all, in the order of those calls; `cargo orbel db reset` erases the database and applies the migrations again.
