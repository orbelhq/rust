use orbel::DomainError;
use uuid::Uuid;

use crate::orders::domain::{Order, OrderLine, Orders};

/// Places an order for a customer.
pub(crate) async fn place_order<O>(orders: &O, customer: String, lines: Vec<OrderLine>) -> Result<Order, DomainError>
where
    O: Orders<Error = DomainError>,
{
    let order = Order::place(Uuid::new_v4().to_string(), customer, lines);
    orders.add(order.clone()).await?;

    Ok(order)
}
