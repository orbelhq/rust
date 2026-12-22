use fake::Fake;
use fake::faker::name::en::Name;
use fake::rand::SeedableRng;
use fake::rand::rngs::StdRng;

use super::application::{CreateUser, UserError, Users};

/// Creates 20 users with plausible names, the same ones each time.
pub(crate) async fn seed(users: &Users) -> Result<(), UserError> {
    let mut random = StdRng::seed_from_u64(1);

    for number in 1..=20 {
        let name = Name().fake_with_rng(&mut random);
        users.create(CreateUser::new(format!("user{number}@example.com"), name)).await?;
    }

    Ok(())
}
