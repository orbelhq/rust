use super::{Order, OrderClosed};

/// Where the orders are kept: a port, which `infrastructure` implements.
pub(crate) trait Orders: Clone + Send + Sync + 'static {
    /// Why an order is not found or not kept, or the refusal of its rule.
    type Error: From<OrderClosed>;

    /// The order of the id. An error when there is none.
    fn find(&self, id: &str) -> impl Future<Output = Result<Order, Self::Error>> + Send;

    /// Keeps a new order.
    fn add(&self, order: Order) -> impl Future<Output = Result<(), Self::Error>> + Send;

    /// Applies a rule to the stored order in one step, and gives what it became: of two calls at once, the second reads
    /// what the first stored.
    fn change(
        &self,
        id: &str,
        rule: impl FnOnce(&mut Order) -> Result<(), Self::Error> + Send,
    ) -> impl Future<Output = Result<Order, Self::Error>> + Send;
}
