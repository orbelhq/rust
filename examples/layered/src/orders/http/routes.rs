use orbel::{DomainError, Routes, get, post};

use super::handlers;
use crate::orders::domain::Orders;

/// The routes of the orders, for the module to declare.
///
/// They are an example, open to anyone: before you put the API online, protect them with `.require_session()`.
/// Without a session, all the clients share the keys of `Idempotency-Key`: they send random ones, such as UUIDs.
pub(crate) fn routes<O: Orders<Error = DomainError>>(orders: O) -> Routes {
    Routes::new([
        post("/orders", handlers::create::<O>).summary("Place an order, once per Idempotency-Key").idempotent(),
        get("/orders/{id}", handlers::show::<O>).summary("Show an order"),
        post("/orders/{id}/pay", handlers::pay::<O>).summary("Pay an order").require_precondition(),
        post("/orders/{id}/cancel", handlers::cancel::<O>).summary("Cancel an order").require_precondition(),
    ])
    .with_state(orders)
}
