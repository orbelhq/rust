use serde::{Deserialize, Serialize};

/// A user as it is stored. The API shows it as a `UserResponse`, its public contract.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub(crate) struct User {
    pub(crate) id: i64,
    pub(crate) email: String,
    pub(crate) name: String,
}
