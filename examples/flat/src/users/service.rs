use orbel::{Check, Page, Paging, Storage, StoreError, Table};

use super::params::{CreateParams, ListParams, UpdateParams};
use super::user::User;

/// Reads and changes the users. Every other domain goes through it.
///
/// An unknown id is a `StoreError::NotFound`, which the API answers with 404, and an email already used a
/// `StoreError::Taken`, answered with 422.
#[derive(Debug, Clone)]
pub(crate) struct UserService {
    table: Table<User>,
}

impl UserService {
    pub(crate) fn new(storage: &Storage) -> Self {
        Self { table: Table::new(storage) }
    }

    pub(crate) async fn list(&self, paging: Paging, params: ListParams) -> Result<Page<User>, StoreError> {
        self.table.select().filter("name", params.name).sort_by(params.sort.as_deref()).paginate(paging).await
    }

    pub(crate) async fn find(&self, id: i64) -> Result<User, StoreError> {
        self.table.find(id).await
    }

    /// Creates a user, active.
    pub(crate) async fn create(&self, params: CreateParams) -> Result<User, StoreError> {
        self.table.create(params.into()).await
    }

    /// Changes the fields given, once `check` accepts what is stored.
    pub(crate) async fn update(&self, id: i64, params: UpdateParams, check: Check<User>) -> Result<User, StoreError> {
        let change = |stored: &mut User| {
            check.pass(stored)?;
            *stored = params.applied_to(stored.clone());
            Ok(())
        };

        Ok(self.table.change(id, change).await?)
    }

    /// Deletes the user, once `check` accepts what is stored.
    pub(crate) async fn delete(&self, id: i64, check: Check<User>) -> Result<(), StoreError> {
        self.table.delete(id, check).await
    }

    /// Deactivates the user in one step: of two requests at once, the second is refused.
    pub(crate) async fn deactivate(&self, id: i64) -> Result<User, StoreError> {
        Ok(self.table.change(id, User::deactivate).await?)
    }
}

impl From<CreateParams> for User {
    fn from(params: CreateParams) -> Self {
        Self {
            // The table gives the id.
            id: 0,
            email: params.email.to_lowercase(),
            name: params.name,
            active: true,
        }
    }
}

impl UpdateParams {
    /// The user with the fields given.
    fn applied_to(self, stored: User) -> User {
        User {
            id: stored.id,
            email: self.email.map_or(stored.email, |email| email.to_lowercase()),
            name: self.name.unwrap_or(stored.name),
            active: stored.active,
        }
    }
}
