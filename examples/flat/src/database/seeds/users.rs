use orbel::{DomainError, Seeder};

use crate::users::{CreateParams, UserService};

/// Adds 20 users with plausible names, the same ones each time, for `cargo orbel db seed`.
pub(crate) async fn users(seeder: &mut Seeder) -> Result<(), DomainError> {
    let service = &UserService::new(seeder.storage());

    seeder
        .add("users", 20, |fake, number| {
            let params = CreateParams { email: format!("user{number}@example.com"), name: fake.name() };

            async move { service.create(params).await }
        })
        .await
}
