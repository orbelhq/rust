//! The orders and their rules. Nothing here comes from outside but what computes.

mod error;
mod order;
mod repository;

pub(crate) use error::OrderClosed;
pub(crate) use order::{Order, OrderLine, OrderStatus};
pub(crate) use repository::Orders;
