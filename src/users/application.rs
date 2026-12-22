use orbel::{Page, Paging, StorageError, Table};
use schemars::JsonSchema;
use serde::Deserialize;
use strum::IntoStaticStr;

use super::domain::{User, UserRefusal, normalized};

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

/// Why a use case fails. The texts are for the logs.
#[derive(Debug, thiserror::Error)]
pub(crate) enum UserError {
    #[error("user {0} does not exist")]
    Missing(i64),
    #[error(transparent)]
    Refused(#[from] UserRefusal),
    #[error(transparent)]
    Storage(StorageError),
}

/// The use cases of the users. Its clones share the same table.
#[derive(Debug, Clone)]
pub(crate) struct Users(Table<User>);

impl Users {
    pub(super) const fn new(table: Table<User>) -> Self {
        Self(table)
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
        // The table gives the id.
        Ok(self.0.create(User { id: 0, email: normalized(&input.email), name: input.name, active: true }).await?)
    }

    /// Changes the fields sent, unless `allow` refuses the stored version: nothing comes between the two.
    pub(crate) async fn update<E: From<UserError> + Send + 'static>(
        &self,
        id: i64,
        input: UpdateUser,
        allow: impl FnOnce(&User) -> Result<(), E> + Send + 'static,
    ) -> Result<User, E> {
        let change = |stored: &mut User| {
            allow(stored)?;
            input.apply(stored);
            Ok(())
        };
        let changed: Result<_, E> = self.0.try_update(id, change).await.map_err(UserError::from)?;

        Ok(changed?.ok_or(UserError::Missing(id))?)
    }

    /// Deactivates the user, unless the rule of the model refuses: nothing comes between the two.
    pub(crate) async fn deactivate(&self, id: i64) -> Result<(), UserError> {
        self.0.try_update(id, User::deactivate).await??.map(drop).ok_or(UserError::Missing(id))
    }

    /// Deletes the user, unless `allow` refuses the stored version.
    pub(crate) async fn delete<E: From<UserError> + Send + 'static>(
        &self,
        id: i64,
        allow: impl FnOnce(&User) -> Result<(), E> + Send + 'static,
    ) -> Result<(), E> {
        let deleted: Result<_, E> = self.0.try_delete(id, allow).await.map_err(UserError::from)?;

        if deleted? { Ok(()) } else { Err(UserError::Missing(id).into()) }
    }
}

impl UpdateUser {
    fn apply(self, user: &mut User) {
        if let Some(email) = self.email {
            user.email = normalized(&email);
        }

        if let Some(name) = self.name {
            user.name = name;
        }
    }
}

impl CreateUser {
    pub(crate) const fn new(email: String, name: String) -> Self {
        Self { email, name }
    }
}

impl From<StorageError> for UserError {
    fn from(error: StorageError) -> Self {
        match error {
            // The email is the only value that two users cannot share.
            StorageError::Duplicate(_) => UserRefusal::EmailTaken.into(),
            error => Self::Storage(error),
        }
    }
}
