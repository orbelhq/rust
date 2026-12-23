use schemars::JsonSchema;
use serde::Serialize;

use super::user::User;

/// The JSON of a user: a stored field that is not listed here is never sent.
#[derive(Debug, Serialize, JsonSchema)]
pub(crate) struct UserResponse {
    id: i64,
    email: String,
    name: String,
    active: bool,
}

impl From<User> for UserResponse {
    fn from(stored: User) -> Self {
        Self { id: stored.id, email: stored.email, name: stored.name, active: stored.active }
    }
}
