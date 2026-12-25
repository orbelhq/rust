use orbel::{Model, Values};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::orders::domain::{Order, OrderLine, OrderStatus};

/// A row of the table `orders`.
#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct OrderRow {
    id: String,
    customer: String,
    #[sqlx(json)]
    lines: Vec<StoredLine>,
    #[sqlx(try_from = "String")]
    status: OrderStatus,
    version: i64,
}

/// A line, as the JSON of the column `lines` keeps it.
#[derive(Debug, Clone, Deserialize)]
struct StoredLine {
    product: String,
    quantity: u32,
    unit_price: u32,
}

impl StoredLine {
    fn json(&self) -> Value {
        json!({ "product": self.product, "quantity": self.quantity, "unit_price": self.unit_price })
    }
}

impl Model for OrderRow {
    type Id = String;

    const TABLE: &'static str = "orders";
    const COLUMNS: &'static [&'static str] = &["customer", "lines", "status", "version"];

    fn id(&self) -> &String {
        &self.id
    }

    fn values(&self) -> Values {
        vec![
            ("customer", self.customer.clone().into()),
            ("lines", self.lines.iter().map(StoredLine::json).collect::<Value>().into()),
            ("status", self.status.name().into()),
            ("version", self.version.into()),
        ]
    }
}

impl From<OrderRow> for Order {
    fn from(row: OrderRow) -> Self {
        let lines = row.lines.into_iter().map(|line| OrderLine {
            product: line.product,
            quantity: line.quantity,
            unit_price: line.unit_price,
        });

        Self { id: row.id, customer: row.customer, lines: lines.collect(), status: row.status, version: row.version }
    }
}

impl From<Order> for OrderRow {
    fn from(order: Order) -> Self {
        let Order { id, customer, lines, status, version } = order;
        let lines = lines.into_iter().map(|line| StoredLine {
            product: line.product,
            quantity: line.quantity,
            unit_price: line.unit_price,
        });

        Self { id, customer, lines: lines.collect(), status, version }
    }
}
