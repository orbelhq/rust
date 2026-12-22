---
name: orbel-domain
description: Add a business domain to an Orbel Rust API (model, inputs, service, handlers, response, routes, test). Use when the API needs a new kind of thing, such as products or orders.
---

# Add a domain

```bash
cargo run --bin orbel -- make resource Product name:string price:float in_stock:bool
```

It writes the domain, from the name of the model in PascalCase and its fields (`string`, `int`, `float`, `bool`,
`array`), 16 at most.

| File | Layer | Holds |
| --- | --- | --- |
| `src/products.rs` | façade | `service`, which joins the layers; `routes`, for `src/routes/api.rs`; the `pub use` of what the other domains use |
| `src/products/interface.rs` | interface | The handlers, and `ProductResponse`, the public JSON |
| `src/products/interface/routes.rs` | interface | The function `routes`, one line for each route |
| `src/products/application.rs` | application | `CreateProduct`, `UpdateProduct`, and the service `Products`; add a `ProductError` with your first rule, as `UserError` |
| `src/products/domain.rs` | domain | `Product`, the model |
| `src/products/infrastructure.rs` | infrastructure | The access to the table: `table` and the impl of `Model` |
| `tests/feature/products.rs` | test | The routes, as a client calls them |

It declares the domain in `src/lib.rs`, its test in `tests/feature/main.rs`, and lists its routes in
the last version of `src/routes/api.rs`, here `V1`. Run `cargo xtask check` after it. With `STORAGE_DRIVER=database`, the table also needs a
migration: skill `orbel-data`.

Design first: `cargo run --bin orbel -- make api openapi.json` does the same for each `POST /v1/products` of an OpenAPI
document in JSON, with the rules of the schema of its body. A domain that exists is left as it is. The command says
why it did not create one, which operations of the document are left to write by hand, and which of its own the document
does not have.

- `interface` calls `application`, which calls `infrastructure`; each may use `domain`, which uses none. Only `interface`
  names HTTP, `axum` or `tower`.
- Another domain reaches products through `crate::products::Products`, received as a parameter:
  `orders::service(storage, products)`. The layers are private modules, and it never reads the table `products`.
- Related models hold the id of the other: a post has `user_id: i64`; the service of the posts lists those of a user with
  `self.0.select().filter("user_id", Some(user_id)).paginate(paging)`.
- A business rule lives in the service, never in a handler: a handler reads the request, calls the service and answers its
  response.
