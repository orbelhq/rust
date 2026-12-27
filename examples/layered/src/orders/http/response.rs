use orbel::{Resource, Versioned};
use schemars::JsonSchema;
use serde::Serialize;

use crate::orders::domain::{Order, OrderLine};

/// The JSON of an order: what is not listed here is never sent.
#[derive(Debug, Serialize, JsonSchema)]
pub(crate) struct OrderResponse {
    id: String,
    customer: String,
    lines: Vec<OrderLineResponse>,
    #[schemars(extend("enum" = ["placed", "paid", "cancelled"]))]
    status: &'static str,
    total: u64,
}

/// The JSON of a line.
#[derive(Debug, Serialize, JsonSchema)]
struct OrderLineResponse {
    product: String,
    quantity: u32,
    unit_price: u32,
}

/// An order, whose `ETag` is its version.
pub(crate) fn shown(order: Order) -> Versioned<Resource<OrderResponse>> {
    Versioned { version: order.version, answer: Resource(order.into()) }
}

impl From<Order> for OrderResponse {
    fn from(order: Order) -> Self {
        let total = order.total();
        let lines = order.lines.into_iter().map(Into::into).collect();

        Self { id: order.id, customer: order.customer, lines, status: order.status.name(), total }
    }
}

impl From<OrderLine> for OrderLineResponse {
    fn from(line: OrderLine) -> Self {
        Self { product: line.product, quantity: line.quantity, unit_price: line.unit_price }
    }
}
