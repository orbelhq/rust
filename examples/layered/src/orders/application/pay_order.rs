use orbel::{Check, DomainError};

use crate::orders::domain::{Order, Orders};

/// Pays an order, once `check` accepts the version of it that is stored.
pub(crate) async fn pay_order<O>(orders: &O, id: &str, check: Check<i64>) -> Result<Order, DomainError>
where
    O: Orders<Error = DomainError>,
{
    let rule = |order: &mut Order| {
        check.pass(&order.version)?;
        Ok(order.pay()?)
    };

    orders.change(id, rule).await
}
