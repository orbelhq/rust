use orbel::DomainError;

use crate::orders::domain::{Order, Orders};

/// Shows an order.
pub(crate) async fn show_order<O>(orders: &O, id: &str) -> Result<Order, DomainError>
where
    O: Orders<Error = DomainError>,
{
    orders.find(id).await
}
