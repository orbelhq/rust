use crate::orders::domain::{Order, OrderError, Orders};

/// Cancels an order, unless it is no longer in the version that the client read.
pub(crate) async fn cancel_order(orders: &impl Orders, id: &str, read: Option<i64>) -> Result<Order, OrderError> {
    let rule = |order: &mut Order| {
        order.expect(read)?;
        order.cancel()
    };

    orders.change(id, rule).await
}
