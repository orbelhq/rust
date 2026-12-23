use orbel::{Created, DomainError, Json, Path, Precondition, Resource, Result, State, Versioned};

use super::params::{OrderId, PlaceOrderParams};
use super::response::{OrderResponse, shown};
use crate::orders::application::{cancel_order, pay_order, place_order, show_order};
use crate::orders::domain::Orders;

type Shown = Result<Versioned<Resource<OrderResponse>>>;

/// Places an order, and answers 201 with its location.
pub(crate) async fn create<O: Orders<Error = DomainError>>(
    State(orders): State<O>,
    Json(params): Json<PlaceOrderParams>,
) -> Result<Versioned<Created<OrderResponse>>> {
    let lines = params.lines.into_iter().map(Into::into).collect();
    let order = place_order(&orders, params.customer, lines).await?;

    Ok(Versioned { version: order.version, answer: Created::new(order.into()) })
}

/// Shows an order. An unknown id answers 404 by itself.
pub(crate) async fn show<O: Orders<Error = DomainError>>(
    State(orders): State<O>,
    Path(OrderId(id)): Path<OrderId>,
) -> Shown {
    Ok(shown(show_order(&orders, &id).await?))
}

/// Pays an order, once: the second time answers 409.
pub(crate) async fn pay<O: Orders<Error = DomainError>>(
    State(orders): State<O>,
    Path(OrderId(id)): Path<OrderId>,
    precondition: Precondition,
) -> Shown {
    Ok(shown(pay_order(&orders, &id, precondition.version()).await?))
}

/// Cancels an order that is not paid.
pub(crate) async fn cancel<O: Orders<Error = DomainError>>(
    State(orders): State<O>,
    Path(OrderId(id)): Path<OrderId>,
    precondition: Precondition,
) -> Shown {
    Ok(shown(cancel_order(&orders, &id, precondition.version()).await?))
}
