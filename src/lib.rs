//! A JSON API built with Orbel for Rust.
//!
//! `bootstrap/app.rs` sets what every domain shares, and `bootstrap/routes.rs` lists the domains of each version. Each
//! domain is a module of this crate, that `cargo orbel make resource` declares here.

mod bootstrap;

pub use bootstrap::api;
