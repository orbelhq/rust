use std::error::Error;
use std::fmt;
use std::mem::take;

use orbel::{Model, Page, Paging, Storage, StorageError, Table, Values};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use strum::IntoStaticStr;

/// A user as it is stored. The API shows it as a `UserResponse`, its public contract.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub(crate) struct User {
    pub(crate) id: i64,
    pub(crate) email: String,
    pub(crate) name: String,
}

impl Model for User {
    const TABLE: &'static str = "users";

    fn id_mut(&mut self) -> &mut i64 {
        &mut self.id
    }

    fn values(&self) -> Values {
        vec![("email", self.email.clone().into()), ("name", self.name.clone().into())]
    }
}

/// The query of a list: `?name=Ada&sort=-id`.
#[derive(Debug, Deserialize, JsonSchema)]
pub(crate) struct ListUsers {
    name: Option<String>,
    sort: Option<Sort>,
}

/// The order of a list: by id unless the client asks for another. Its text is the one that the table reads.
#[derive(Debug, Deserialize, JsonSchema, IntoStaticStr)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
enum Sort {
    Id,
    #[serde(rename = "-id")]
    #[strum(serialize = "-id")]
    IdDescending,
    Name,
    #[serde(rename = "-name")]
    #[strum(serialize = "-name")]
    NameDescending,
}

/// What it takes to create a user.
#[derive(Debug, Deserialize, JsonSchema)]
pub(crate) struct CreateUser {
    #[schemars(email, length(max = 254))]
    email: String,
    #[schemars(length(min = 1, max = 80))]
    name: String,
}

/// The changes of a user: only the fields sent change.
#[derive(Debug, Deserialize, JsonSchema)]
pub(crate) struct UpdateUser {
    #[schemars(email, length(max = 254))]
    email: Option<String>,
    #[schemars(length(min = 1, max = 80))]
    name: Option<String>,
}

/// Why a use case fails.
#[derive(Debug)]
pub(crate) enum UserError {
    Missing(i64),
    EmailTaken,
    Storage(StorageError),
}

/// The use cases of the users. Its clones share the same table.
#[derive(Debug, Clone)]
pub(crate) struct Users(Table<User>);

impl Users {
    pub(crate) fn new(storage: &Storage) -> Self {
        Self(Table::new(storage))
    }

    /// A page of the users of that name, if any, in the order of the query.
    pub(crate) async fn list(&self, query: ListUsers, paging: Paging) -> Result<Page<User>, UserError> {
        let sort = query.sort.map(Into::into);

        Ok(self.0.select().filter("name", query.name).sort_by(sort).paginate(paging).await?)
    }

    pub(crate) async fn find(&self, id: i64) -> Result<User, UserError> {
        self.0.find(id).await?.ok_or(UserError::Missing(id))
    }

    pub(crate) async fn create(&self, input: CreateUser) -> Result<User, UserError> {
        self.check_free(Some(&input.email), None).await?;

        // The table gives the id.
        Ok(self.0.create(User { id: 0, email: input.email, name: input.name }).await?)
    }

    /// Changes the fields sent: two changes at once cannot undo each other.
    pub(crate) async fn update(&self, id: i64, input: UpdateUser) -> Result<User, UserError> {
        self.check_free(input.email.as_deref(), Some(id)).await?;

        self.0.update(id, |user| input.apply(user)).await?.ok_or(UserError::Missing(id))
    }

    pub(crate) async fn delete(&self, id: i64) -> Result<(), UserError> {
        if self.0.delete(id).await? { Ok(()) } else { Err(UserError::Missing(id)) }
    }

    /// Refuses an email that another user than `owner` has. When two requests take it at once, only the constraint of a
    /// database refuses the second one: JSON files have none.
    async fn check_free(&self, email: Option<&str>, owner: Option<i64>) -> Result<(), UserError> {
        let Some(email) = email else { return Ok(()) };
        let holder = self.0.select().filter("email", Some(email)).first().await?;
        let other = holder.filter(|user| Some(user.id) != owner);

        other.map_or(Ok(()), |_| Err(UserError::EmailTaken))
    }
}

impl UpdateUser {
    fn apply(self, user: &mut User) {
        user.email = self.email.unwrap_or_else(|| take(&mut user.email));
        user.name = self.name.unwrap_or_else(|| take(&mut user.name));
    }
}

impl CreateUser {
    pub(super) const fn new(email: String, name: String) -> Self {
        Self { email, name }
    }
}

impl fmt::Display for UserError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing(id) => write!(formatter, "user {id} does not exist"),
            Self::EmailTaken => formatter.write_str("a user already has this email"),
            Self::Storage(error) => error.fmt(formatter),
        }
    }
}

impl Error for UserError {}

impl From<StorageError> for UserError {
    fn from(error: StorageError) -> Self {
        Self::Storage(error)
    }
}

#[cfg(test)]
mod tests {
    use orbel::StorageError;

    use super::UserError;

    #[test]
    fn says_why_a_use_case_fails() {
        let storage = StorageError::UnknownColumn { table: "users", column: "age" };
        let reason = storage.to_string();

        assert_eq!(UserError::Missing(7).to_string(), "user 7 does not exist");
        assert_eq!(UserError::EmailTaken.to_string(), "a user already has this email");
        assert_eq!(UserError::Storage(storage).to_string(), reason);
    }
}
