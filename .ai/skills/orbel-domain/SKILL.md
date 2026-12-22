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
| `src/products/domain.rs` | domain | `Product`, the model; add its rules, and a `ProductRefusal` that names what they refuse, as `UserRefusal` |
| `src/products/infrastructure.rs` | infrastructure | The access to the table: `table` and the impl of `Model` |
| `tests/feature/products.rs` | test | The routes, as a client calls them |

It declares the domain in `src/lib.rs`, its test in `tests/feature/main.rs`, and adds one line to the list of the last
version in `src/routes/api.rs`: `&[crate::users::routes, crate::products::routes]`. Run
`cargo xtask check` after it. With `STORAGE_DRIVER=database`, the table also needs a
migration: skill `orbel-data`.

Design first: `cargo run --bin orbel -- make api openapi.json` does the same for each `POST /v1/products` of an OpenAPI
document in JSON, with the rules of the schema of its body, its defaults and its fields that take `null`. A domain that exists is left as it is. The command says
why it did not create one, which operations of the document are left to write by hand, and which of its own the document
does not have. It exits with 1 when it refuses one.

A domain that needs more than the storage takes it from the `Context` of `src/context.rs`: add a field, such as `pub(crate)
sessions: Sessions`, build it in `src/routes/api.rs`, and read it in `routes(context)` of the domain.

- `interface` calls `application`, which calls `infrastructure`; each may use `domain`, which uses none. Only `interface`
  names HTTP, `axum` or `tower`.
- Another domain reaches products through `crate::products::Products`, received as a parameter:
  `orders::service(storage, products)`. The layers are private modules, and it never reads the table `products`,
  but in a transaction that changes both: skill `orbel-data`.
- Related models hold the id of the other: a post has `user_id: i64`; the service of the posts lists those of a user with
  `self.0.select().filter("user_id", Some(user_id)).paginate(paging)`.
- A business rule is a method of the model that changes it or refuses, `User::deactivate`, tested beside it. The use case
  runs it in the write, `self.0.try_update(id, User::deactivate)`, so that no other change comes between the two. A rule that
  needs more than one model is in the service. When the refusals of a domain are more than three, group those of one subject
  in an enum of their own, with its own `From<...> for Problem`. A handler reads the request, calls the service and answers its response.
