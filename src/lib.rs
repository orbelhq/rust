//! A JSON API built with Orbel for Rust.
//!
//! Each domain is a module of this crate: `users.rs` is its façade, `users/interface.rs` its HTTP layer and
//! `users/application.rs` its models and use cases. `routes.rs` builds the API, and `routes/v1.rs` holds the routes of
//! its version 1.

mod routes;
mod users;

pub use routes::{api, migrations, seed};
