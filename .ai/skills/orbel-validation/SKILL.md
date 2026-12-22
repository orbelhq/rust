---
name: orbel-validation
description: Validate the input of an Orbel Rust endpoint with serde and schemars. Use when a route takes a body, a query string or an uploaded file.
---

# Validate input

The input is a struct of the application layer, in `src/<domain>/application.rs`:

```rust
#[derive(Debug, Deserialize, JsonSchema)]
pub(crate) struct CreateUser {
    #[schemars(email, length(max = 254))]
    email: String,
    #[schemars(length(min = 1, max = 80))]
    name: String,
}
```

A handler takes it as `Json<CreateUser>`, `Query<...>` or `Form<...>`. Only the fields of the struct reach it. A failure
answers `422` with every wrong field, before the handler runs:
`{"errors": {"email": ["The email field must be a valid email address."]}}`.

| Field | Meaning |
| --- | --- |
| `name: String` | Must be sent; add `length(min = 1)` to refuse an empty text |
| `name: Option<String>` | May be missing; `null` answers `422` |
| `#[serde(default)] seat: Patch<String>` | Takes `null`. On a `PATCH`: `{"seat": null}` clears it, `{}` keeps it |
| `sort: Option<Sort>`, an enum with the same derives | One of its variants |

| `#[schemars(...)]` | Rule |
| --- | --- |
| `email`, `url` | Format of a text |
| `extend("format" = "date")` | Another format: `date`, `date-time`, `uuid` |
| `length(min = 3, max = 80)` | Length of a text, or count of a list |
| `range(min = 1, max = 100)` | Value of a number |
| `regex(pattern = "^[a-z]+$")` | Pattern of a text |

A rule that these cannot write, such as an end after a start, is a type that checks itself, with
`#[serde(try_from = "...")]`. It is read once the other rules hold, so its error comes alone. So does that of an `Image`.

A value that two models cannot share is a constraint, which alone refuses the second of two requests at once: the column in
`Model::UNIQUE`, for the JSON files, and `UNIQUE` in the migration. The write then fails with `StorageError::Duplicate`, a
`409`; `From<StorageError> for UserError` makes it `UserRefusal::EmailTaken`, a `422` on the field.

The row of another table exists when the service that keeps it finds it. A foreign key also holds it, in a database, whose
refusal is a `StorageError::Reference`, a `409`:

- In a `CREATE TABLE`, `FOREIGN KEY (user_id) REFERENCES users (id)` on a line of its own, on every database: MySQL ignores
  a `REFERENCES` written after a column.
- For a column added later, `ALTER TABLE orders ADD FOREIGN KEY (user_id) REFERENCES users (id)` on PostgreSQL and MySQL.
  SQLite has only `ALTER TABLE orders ADD COLUMN user_id INTEGER REFERENCES users (id)`.

## Uploads

```rust
#[derive(Debug, Deserialize, JsonSchema)]
pub(crate) struct CreateAvatar {
    avatar: Image,
}
```

`Form<CreateAvatar>` reads `multipart/form-data`, up to 10 MB; another body answers `415`. An `Image` is a JPEG, PNG, GIF
or WebP by its content, an `Upload` any file. `uploads.store(input.avatar.0, "avatars")`, with the `Uploads` of the
`Context`, made in `src/routes/api.rs` by `Uploads::new(&config.upload_path)`, keeps it under a random name and returns
`uploads/avatars/9f2c1ab3e4d5f607.png`, to save in the model. `uploads.delete(&path)` deletes it, when its model goes or
takes another file. `uploads.locate(&path)` gives its place on the disk, to send it with `ServeFile` of `tower-http` (`cargo add tower-http --features fs`) once
the handler has checked that the client may read it: with `Content-Disposition: attachment` when it is no image.
