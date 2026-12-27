//! The rows of development.

use std::error::Error;

use orbel::StoreError;
use orbel::testing::Client;

type Test = Result<(), Box<dyn Error + Send + Sync>>;

#[tokio::test]
async fn seeds_twenty_users_once() -> Test {
    let client = Client::new(app::api).await?;

    assert_eq!(client.api().seed().await?, [(String::from("users"), 20)]);
    assert!(matches!(client.api().seed().await, Err(StoreError::Taken("email"))));
    Ok(())
}
