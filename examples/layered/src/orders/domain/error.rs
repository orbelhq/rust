use std::error::Error;
use std::fmt;

use super::OrderStatus;

/// The order was paid or cancelled: it changes no more.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct OrderClosed(pub(crate) OrderStatus);

impl fmt::Display for OrderClosed {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "The order is already {}.", self.0.name())
    }
}

impl Error for OrderClosed {}
