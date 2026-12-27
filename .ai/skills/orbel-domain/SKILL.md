---
name: orbel-domain
description: Add a business domain to an Orbel Rust API (model, params, service, handlers, response, routes, test). Use when the API needs a new kind of thing, such as products or orders.
---

# Add a domain

```bash
cargo orbel make resource Product name:string price:number in_stock:boolean
cargo orbel migrate
```

The first word is the name of the model in PascalCase, then come its fields, 16 at most: `string`, `email`, `url`,
`uuid`, `date`, `datetime`, `integer`, `number` or `boolean`. It writes a flat folder, with a file per role:

| File | Holds |
| --- | --- |
| `src/products.rs` | The modules of the domain, and the `pub(crate) use` of its routes and of what the others use |
| `src/products/routes.rs` | `routes(app)`: the list of its endpoints |
| `src/products/handlers.rs` | What answers each route |
| `src/products/params.rs` | `ListParams`, `CreateParams` and `UpdateParams`: what a client sends |
| `src/products/response.rs` | `ProductResponse`, the public JSON |
| `src/products/service.rs` | `ProductService`: `list`, `find`, `create`, `update`, `delete`, on its table |
| `src/products/product.rs` | `Product`: what is stored, and its business rules |
| `src/database/migrations/<number>_create_products.sql` | Its table |
| `tests/feature/products.rs` | The tests that call its routes as a client does |

It declares the domain in `src/lib.rs` and its test in `tests/feature/main.rs`. Orbel finds the domain, and serves
the `routes` that it exports under `/v1` and each later version. Then add the bounds of each field to `params.rs`, a `UNIQUE`
constraint to the migration where one is needed, and run `cargo orbel check`.

Design first: when the contract is already an OpenAPI document in JSON, `cargo orbel make api openapi.json` writes a
domain for each `POST /v1/products` in it, with the fields and the bounds of its body. A refused path comes with its
reason: write that domain with `make resource`, then add the rule by hand.

- The table of AGENTS.md, "Where code goes", says what each file may use: `cargo xtask check` refuses the rest.
- Another domain reaches the products through `ProductService`, which `src/products.rs` exports, received by its
  service: `OrderService::new(storage)` holds a `ProductService::new(storage)`. It never reads the table `products`.
- Related models hold the id of the other: a post has `user_id: i64`, and the service of the posts lists those of a user
  with `self.table.select().filter("user_id", Some(user_id)).paginate(paging)`.
- A business rule lives in the model or in the service, never in a handler: skill `orbel-data`.

# In layers

When the rules of a domain weigh more than its storage, write it in layers: AGENTS.md says what each one holds, and
`examples/layered/` shows the orders. In a project without the examples, they are at
https://github.com/orbelhq/rust/tree/1.x/examples/layered.

1. `domain/`: the entity and its rules, its errors, with `#[derive(thiserror::Error)]` (`cargo add thiserror`), and the
   port of its storage, a trait. It uses its own files and what computes in the standard library.
2. `application/`: a function for each use case, `pay_order(orders, id, read)`, that receives the port.
3. `infrastructure/`: the adapter of the port, on a table or another API. `Table::change` gives back the error of the
   rule in `Changed::Refused`.
4. `http/`: the routes, the handlers, the params and the response. A handler calls a use case, never the port.
5. `module.rs`: `routes(app)` gives the adapter to the routes, and `impl From<OrderError> for Problem` gives a status to
   each error. `src/orders.rs` exports the first one: `pub(crate) use module::routes;`.
6. To call another domain, a use case asks for a port, such as the trait `Prices`. Its adapter, in `infrastructure/`,
   holds the `ProductService`, and `module.rs` builds it: `ProductService::new(app.storage())`.
7. `service.rs`, only when another domain calls this one: `OrderService::new(storage)` builds the adapters and gives the
   use cases that the others may call. `src/orders.rs` exports it.

Each layer is a module, `domain.rs` beside `domain/`, which exports what the next one uses.
