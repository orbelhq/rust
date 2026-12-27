use orbel::{Changed, Storage, StoreError, Table};

use super::order_row::OrderRow;
use crate::orders::domain::{Order, OrderError, Orders};

/// The orders in their table: the adapter of the port.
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
    async fn find(&self, id: &str) -> Result<Order, OrderError> {
        Ok(self.table.find(id).await?.into())
    }

    async fn add(&self, order: Order) -> Result<(), OrderError> {
        self.table.create(order.into()).await?;

        Ok(())
    }

    async fn change(
        &self,
        id: &str,
        rule: impl FnOnce(&mut Order) -> Result<(), OrderError> + Send,
    ) -> Result<Order, OrderError> {
        let change = |stored: &mut OrderRow| {
            let mut order = stored.clone().into();
            rule(&mut order)?;
            *stored = order.into();
            Ok(())
        };

        // The refusal of the rule comes back as the domain wrote it.
        self.table.change(id, change).await.map(Into::into).map_err(|error| match error {
            Changed::Refused(refusal) => refusal,
            Changed::Store(error) => error.into(),
        })
    }
}

/// The error of the table, in the words of the domain.
impl From<StoreError> for OrderError {
    fn from(error: StoreError) -> Self {
        match error {
            StoreError::NotFound { id, .. } => Self::Missing(id),
            error => Self::Unavailable(error.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tells_a_missing_order_from_a_failure_of_the_table() {
        let missing = StoreError::NotFound { resource: String::from("order"), id: String::from("1") };

        assert!(matches!(missing.into(), OrderError::Missing(id) if id == "1"));
        assert!(matches!(StoreError::Taken("id").into(), OrderError::Unavailable(cause) if cause.is::<StoreError>()));
    }
}
