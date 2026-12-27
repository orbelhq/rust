use crate::orders::domain::{Order, OrderError, Orders};

/// Shows an order.
pub(crate) async fn show_order(orders: &impl Orders, id: &str) -> Result<Order, OrderError> {
    orders.find(id).await
}
