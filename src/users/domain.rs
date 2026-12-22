use serde::{Deserialize, Serialize};

/// A user as it is stored. The API shows it as a `UserResponse`, its public contract.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub(crate) struct User {
    pub(crate) id: i64,
    pub(crate) email: String,
    pub(crate) name: String,
    pub(crate) active: bool,
}

/// What the users refuse, by a rule of the model or a constraint of the table. The texts are for the logs: `interface`
/// writes those of the clients, with their status.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum UserRefusal {
    #[error("a user already has this email")]
    EmailTaken,
    #[error("the user is already deactivated")]
    AlreadyDeactivated,
}

impl User {
    /// Deactivates the user, once.
    pub(super) const fn deactivate(&mut self) -> Result<(), UserRefusal> {
        if !self.active {
            return Err(UserRefusal::AlreadyDeactivated);
        }

        self.active = false;
        Ok(())
    }
}

/// The address in lower case, so that `Ada@example.com` and `ada@example.com` are one user.
pub(super) fn normalized(email: &str) -> String {
    email.to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::{User, UserRefusal};

    fn ada(active: bool) -> User {
        User { id: 1, email: String::from("ada@example.com"), name: String::from("Ada"), active }
    }

    #[test]
    fn deactivates_an_active_user() {
        let mut user = ada(true);

        assert_eq!(user.deactivate(), Ok(()));
        assert!(!user.active);
    }

    #[test]
    fn refuses_to_deactivate_a_user_twice() {
        let mut user = ada(false);

        assert_eq!(user.deactivate(), Err(UserRefusal::AlreadyDeactivated));
        assert!(!user.active);
    }
}
