//! A JSON API built with Orbel for Rust.
//!
//! Each domain is a module of this crate: `users.rs` is its façade, `users/interface.rs` its HTTP layer and
//! `users/application.rs` its models and use cases. `routes.rs` declares the versions of the API.

mod database;
mod routes;
mod users;

pub use routes::api;
