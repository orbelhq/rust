use orbel::{App, Problem, Routes, StatusCode, StoreError};

use super::domain::OrderError;
use super::http;
use super::infrastructure::SqlOrders;

/// The routes of the orders, whose port is bound to its adapter.
pub(crate) fn routes(app: &App) -> Routes {
    http::routes(SqlOrders::new(app.storage()))
}

/// The status of each refusal of the domain, which knows nothing of HTTP.
impl From<OrderError> for Problem {
    fn from(error: OrderError) -> Self {
        let status = match error {
            OrderError::Closed(_) => StatusCode::CONFLICT,
            OrderError::Stale => StatusCode::PRECONDITION_FAILED,
            OrderError::Missing(_) => StatusCode::NOT_FOUND,
            // The adapter gives the error of its table: 503 when the database is down. Any other is a logged 500.
            OrderError::Unavailable(cause) => {
                return cause.downcast::<StoreError>().map_or_else(Self::internal, |error| (*error).into());
            }
        };

        Self::new(status, error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use std::io;

    use super::*;
    use crate::orders::domain::OrderStatus;

    #[test]
    fn gives_each_refusal_its_status() {
        let of_the_table = OrderError::Unavailable(StoreError::Taken("id").into());
        let of_another = OrderError::Unavailable(io::Error::other("broken").into());

        for (error, status) in [
            (OrderError::Closed(OrderStatus::Paid), StatusCode::CONFLICT),
            (OrderError::Stale, StatusCode::PRECONDITION_FAILED),
            (OrderError::Missing(String::from("1")), StatusCode::NOT_FOUND),
            (of_the_table, StatusCode::UNPROCESSABLE_ENTITY),
            (of_another, StatusCode::INTERNAL_SERVER_ERROR),
        ] {
            assert_eq!(Problem::from(error).status(), status);
        }
    }
}
