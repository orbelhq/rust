//! The rows of development.

use std::error::Error;

use orbel::DomainError;
use orbel::testing::Client;

type Test = Result<(), Box<dyn Error>>;

#[tokio::test]
async fn seeds_twenty_users_once() -> Test {
    let client = Client::new(app::api).await?;

    assert_eq!(client.api().seed().await?, [(String::from("users"), 20)]);
    assert!(matches!(client.api().seed().await, Err(DomainError::Taken("email"))));
    Ok(())
}
