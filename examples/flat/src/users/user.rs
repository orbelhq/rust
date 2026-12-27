use orbel::{Model, StoreError, Values};

/// What is stored of a user.
///
/// The API shows it as a `UserResponse`, its public contract.
#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct User {
    pub(crate) id: i64,
    pub(crate) email: String,
    pub(crate) name: String,
    pub(crate) active: bool,
}

impl User {
    /// Makes the user inactive. A user is deactivated once: the API answers 409 to the second time.
    pub(crate) fn deactivate(&mut self) -> Result<(), StoreError> {
        if !self.active {
            return Err(StoreError::refused("The user is already deactivated."));
        }

        self.active = false;
        Ok(())
    }
}

impl Model for User {
    type Id = i64;

    const TABLE: &'static str = "users";
    const COLUMNS: &'static [&'static str] = &["email", "name", "active"];

    fn id(&self) -> &i64 {
        &self.id
    }

    fn values(&self) -> Values {
        vec![("email", self.email.clone().into()), ("name", self.name.clone().into()), ("active", self.active.into())]
    }
}
