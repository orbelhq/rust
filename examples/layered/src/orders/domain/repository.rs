use super::{Order, OrderError};

/// Where the orders are kept: a port, which `infrastructure` implements.
pub(crate) trait Orders: Clone + Send + Sync + 'static {
    /// The order of the id. An error when there is none.
    fn find(&self, id: &str) -> impl Future<Output = Result<Order, OrderError>> + Send;

    /// Keeps a new order.
    fn add(&self, order: Order) -> impl Future<Output = Result<(), OrderError>> + Send;

    /// Applies a rule to the stored order in one step, and gives what it became: of two calls at once, the second reads
    /// what the first stored.
    fn change(
        &self,
        id: &str,
        rule: impl FnOnce(&mut Order) -> Result<(), OrderError> + Send,
    ) -> impl Future<Output = Result<Order, OrderError>> + Send;
}
