//! The orders and their rules: the standard library alone, and `thiserror`, which only writes the text of the errors.

mod error;
mod order;
mod repository;

pub(crate) use error::OrderError;
pub(crate) use order::{Order, OrderLine, OrderStatus};
pub(crate) use repository::Orders;
