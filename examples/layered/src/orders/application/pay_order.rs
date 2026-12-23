use crate::orders::domain::{Order, OrderError, Orders};

/// Pays an order, unless it is no longer in the version that the client read.
pub(crate) async fn pay_order(orders: &impl Orders, id: &str, read: Option<i64>) -> Result<Order, OrderError> {
    let rule = |order: &mut Order| {
        order.expect(read)?;
        order.pay()
    };

    orders.change(id, rule).await
}
