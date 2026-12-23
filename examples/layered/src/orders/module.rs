use orbel::{App, DomainError, Routes};

use super::domain::OrderClosed;
use super::http;
use super::infrastructure::SqlOrders;

/// The routes of the orders, whose port is bound to its adapter.
pub(crate) fn routes(app: &App) -> Routes {
    http::routes(SqlOrders::new(app.storage()))
}

/// The client reads the reason of the domain in a 409.
impl From<OrderClosed> for DomainError {
    fn from(refusal: OrderClosed) -> Self {
        Self::refused(refusal.to_string())
    }
}
