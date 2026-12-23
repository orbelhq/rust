use orbel::{DomainError, Storage, Table};

use super::order_row::OrderRow;
use crate::orders::domain::{Order, Orders};

/// The orders in their table.
///
/// An unknown id is a `DomainError::NotFound`, which the API answers with 404.
#[derive(Debug, Clone)]
pub(crate) struct SqlOrders {
    table: Table<OrderRow>,
}

impl SqlOrders {
    pub(crate) fn new(storage: &Storage) -> Self {
        Self { table: Table::new(storage) }
    }
}

impl Orders for SqlOrders {
    type Error = DomainError;

    async fn find(&self, id: &str) -> Result<Order, DomainError> {
        Ok(self.table.find(id).await?.into())
    }

    async fn add(&self, order: Order) -> Result<(), DomainError> {
        self.table.create(order.into()).await?;

        Ok(())
    }

    async fn change(
        &self,
        id: &str,
        rule: impl FnOnce(&mut Order) -> Result<(), DomainError> + Send,
    ) -> Result<Order, DomainError> {
        let change = |stored: &mut OrderRow| {
            let mut order = stored.clone().into();
            rule(&mut order)?;
            *stored = order.into();
            Ok(())
        };

        Ok(self.table.change(id, change).await?.into())
    }
}
