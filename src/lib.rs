//! A JSON API built with Orbel for Rust.
//!
//! Each domain is a module of this crate, that `cargo orbel make resource` declares here. Orbel finds it, and serves
//! the routes that it exports. `bootstrap/app.rs` holds what the project adds.

mod bootstrap;

orbel::project!();
