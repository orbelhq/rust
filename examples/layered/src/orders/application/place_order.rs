use uuid::Uuid;

use crate::orders::domain::{Order, OrderError, OrderLine, Orders};

/// Places an order for a customer.
pub(crate) async fn place_order(
    orders: &impl Orders,
    customer: String,
    lines: Vec<OrderLine>,
) -> Result<Order, OrderError> {
    let order = Order::place(Uuid::new_v4().to_string(), customer, lines);
    orders.add(order.clone()).await?;

    Ok(order)
}
