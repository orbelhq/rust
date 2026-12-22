//! A JSON API built with Orbel for Rust.
//!
//! Each domain is a module of this crate: `users.rs` is its façade, and `users/` holds its four layers, `interface.rs`,
//! `application.rs`, `domain.rs` and `infrastructure.rs`. `routes.rs` builds the API, and `routes/v1.rs` holds the
//! routes of its version 1, one function for each domain.

mod routes;
mod users;

pub use routes::{api, migrations, seed};
