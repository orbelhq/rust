use super::OrderError;

/// Where an order stands: placed, then paid or cancelled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OrderStatus {
    Placed,
    Paid,
    Cancelled,
}

impl OrderStatus {
    const ALL: [Self; 3] = [Self::Placed, Self::Paid, Self::Cancelled];

    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Placed => "placed",
            Self::Paid => "paid",
            Self::Cancelled => "cancelled",
        }
    }
}

impl TryFrom<String> for OrderStatus {
    type Error = String;

    fn try_from(name: String) -> Result<Self, String> {
        Self::ALL.into_iter().find(|status| status.name() == name).ok_or_else(|| format!("`{name}` is no status"))
    }
}

/// What a customer orders of one product. The price of a unit is in cents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct OrderLine {
    pub(crate) product: String,
    pub(crate) quantity: u32,
    pub(crate) unit_price: u32,
}

/// An order, whose version grows at each change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Order {
    pub(crate) id: String,
    pub(crate) customer: String,
    pub(crate) lines: Vec<OrderLine>,
    pub(crate) status: OrderStatus,
    pub(crate) version: i64,
}

impl Order {
    /// A new order, in its first version.
    pub(crate) const fn place(id: String, customer: String, lines: Vec<OrderLine>) -> Self {
        Self { id, customer, lines, status: OrderStatus::Placed, version: 1 }
    }

    /// What the customer pays, in cents.
    pub(crate) fn total(&self) -> u64 {
        self.lines.iter().map(|line| u64::from(line.quantity) * u64::from(line.unit_price)).sum()
    }

    /// Refuses when the client read another version. Without one, any version is accepted.
    pub(crate) fn expect(&self, read: Option<i64>) -> Result<(), OrderError> {
        if read.is_none_or(|version| version == self.version) { Ok(()) } else { Err(OrderError::Stale) }
    }

    /// Pays the order, once, and never after it was cancelled.
    pub(crate) fn pay(&mut self) -> Result<(), OrderError> {
        self.close(OrderStatus::Paid)
    }

    /// Cancels the order, until it is paid.
    pub(crate) fn cancel(&mut self) -> Result<(), OrderError> {
        self.close(OrderStatus::Cancelled)
    }

    fn close(&mut self, status: OrderStatus) -> Result<(), OrderError> {
        if self.status != OrderStatus::Placed {
            return Err(OrderError::Closed(self.status));
        }

        self.status = status;
        self.version += 1;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placed() -> Order {
        let lines = vec![
            OrderLine { product: String::from("Lamp"), quantity: 2, unit_price: 3550 },
            OrderLine { product: String::from("Desk"), quantity: 1, unit_price: 12000 },
        ];

        Order::place(String::from("1"), String::from("Ada"), lines)
    }

    #[test]
    fn costs_the_sum_of_its_lines() {
        assert_eq!(placed().total(), 19100);
    }

    #[test]
    fn gets_a_new_version_when_it_is_paid() -> Result<(), OrderError> {
        let mut order = placed();
        order.pay()?;

        assert_eq!((order.status, order.version), (OrderStatus::Paid, 2));
        Ok(())
    }

    #[test]
    fn changes_no_more_once_it_is_closed() -> Result<(), OrderError> {
        let mut order = placed();
        order.cancel()?;

        assert!(matches!(order.pay(), Err(OrderError::Closed(OrderStatus::Cancelled))));
        assert_eq!(order.version, 2);
        Ok(())
    }

    #[test]
    fn is_expected_in_the_version_that_was_read() {
        assert!(placed().expect(None).is_ok());
        assert!(placed().expect(Some(1)).is_ok());
        assert!(matches!(placed().expect(Some(2)), Err(OrderError::Stale)));
    }

    #[test]
    fn reads_a_status_by_its_name() {
        assert_eq!(OrderStatus::try_from(String::from("paid")), Ok(OrderStatus::Paid));
        assert_eq!(OrderStatus::try_from(String::from("sent")), Err(String::from("`sent` is no status")));
    }
}
