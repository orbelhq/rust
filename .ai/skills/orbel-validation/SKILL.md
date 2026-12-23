---
name: orbel-validation
description: Validate the input of an Orbel Rust endpoint with serde and schemars. Use when a route takes a body, a query string or an uploaded file.
---

# Validate input

The input is a struct of `src/<domain>/params.rs`:

```rust
#[derive(Debug, Deserialize, JsonSchema)]
pub(crate) struct CreateParams {
    #[schemars(email, length(max = 254))]
    pub(crate) email: String,
    #[schemars(length(min = 1, max = 80))]
    pub(crate) name: String,
}
```

A handler takes it as `Json<CreateParams>`, `Query<...>` or `Form<...>`. Only the fields of the struct reach it. A failure
answers `422` with every wrong field, before the handler runs:
`{"errors": {"email": ["The email field must be a valid email address."]}}`.

| Field | Meaning |
| --- | --- |
| `name: String` | Must be sent; add `length(min = 1)` to refuse an empty text |
| `name: Option<String>` | May be missing; `null` answers `422` |
| `#[serde(default)] seat: Patch<String>` | Takes `null`. On a `PATCH`: `{"seat": null}` clears it, `{}` keeps it |
| `#[schemars(extend("enum" = ["id", "-id"]))] sort: Option<String>` | One of these values; an enum with the same derives says the same |

| `#[schemars(...)]` | Rule |
| --- | --- |
| `email`, `url` | Format of a text |
| `extend("format" = "date")` | Another format: `date`, `date-time`, `uuid` |
| `length(min = 3, max = 80)` | Length of a text, or count of a list |
| `range(min = 1, max = 100)` | Value of a number |
| `regex(pattern = "^[a-z]+$")` | Pattern of a text |

A rule that these cannot write, such as an end after a start, is a type that checks itself, with
`#[serde(try_from = "...")]`. It is read once the other rules hold, so its error comes alone. So does that of an `Image`.

- A unique value is a `UNIQUE` constraint of the migration, which alone refuses the second of two requests at once: `422` on
  the field by itself.
- That another resource exists is a rule of the service: `self.venues.find(params.venue_id).await?` answers `404` when it does
  not. A foreign key also holds it: skill `orbel-data`.

## Uploads

```rust
#[derive(Debug, Deserialize, JsonSchema)]
pub(crate) struct CreateParams {
    pub(crate) avatar: Image,
}
```

`Form<CreateParams>` reads `multipart/form-data`, up to 10 MB; another body answers `415`. An `Image` is a JPEG, PNG, GIF
or WebP by its content, an `Upload` any file. `uploads.store(params.avatar.0, "avatars")`, with the
`app.uploads()` that `routes` gives to the service, keeps it under a random name and returns
`uploads/avatars/9f2c1ab3e4d5f607.png`, to save in the model. `uploads.delete(&path)` deletes it, when its model goes or
takes another file. `uploads.locate(&path)` gives its place on the disk, to send it with `ServeFile` of `tower-http` (`cargo add tower-http --features fs`) once
the handler has checked that the client may read it: with `Content-Disposition: attachment` when it is no image.
