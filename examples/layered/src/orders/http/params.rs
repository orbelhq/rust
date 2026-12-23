use schemars::JsonSchema;
use serde::Deserialize;

use crate::orders::domain::OrderLine;

/// What a request that places an order must give.
#[derive(Debug, Deserialize, JsonSchema)]
pub(crate) struct PlaceOrderParams {
    #[schemars(length(min = 1, max = 80))]
    pub(crate) customer: String,
    #[schemars(length(min = 1, max = 50))]
    pub(crate) lines: Vec<OrderLineParams>,
}

/// What it orders of one product. The price of a unit is in cents.
#[derive(Debug, Deserialize, JsonSchema)]
pub(crate) struct OrderLineParams {
    #[schemars(length(min = 1, max = 80))]
    product: String,
    #[schemars(range(min = 1, max = 1000))]
    quantity: u32,
    #[schemars(range(max = 100_000_000))]
    unit_price: u32,
}

/// The id of an order in a path, a UUID.
#[derive(Debug, Deserialize, JsonSchema)]
pub(crate) struct OrderId(#[schemars(extend("format" = "uuid"))] pub(crate) String);

impl From<OrderLineParams> for OrderLine {
    fn from(params: OrderLineParams) -> Self {
        Self { product: params.product, quantity: params.quantity, unit_price: params.unit_price }
    }
}
