use std::error::Error;

use super::OrderStatus;

/// Why the orders refuse, without a word of HTTP.
#[derive(Debug, thiserror::Error)]
pub(crate) enum OrderError {
    /// The order was paid or cancelled: it changes no more.
    #[error("The order is already {}.", .0.name())]
    Closed(OrderStatus),
    /// The order is no longer in the version that the client read.
    #[error("The order has changed since you read it.")]
    Stale,
    /// No order has this id.
    #[error("No order has the id {0}.")]
    Missing(String),
    /// What keeps the orders failed.
    #[error("The orders cannot be read or written.")]
    Unavailable(#[source] Box<dyn Error + Send + Sync>),
}
