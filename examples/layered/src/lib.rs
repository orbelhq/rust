//! An API of one domain in layers, the orders: their rules are plain Rust, in `src/orders/domain/`.

mod bootstrap;
mod orders;

pub use bootstrap::api;
