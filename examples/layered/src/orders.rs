//! The orders: their rules are in `domain`, and their use cases in `application`.

mod application;
mod domain;
mod http;
mod infrastructure;
mod module;

pub(crate) use module::routes;
