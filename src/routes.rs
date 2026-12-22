mod v1;

use std::error::Error;
use std::time::Duration;

use orbel::{Api, App, Config, Storage, StorageError, Throttle};
use sqlx::migrate::Migrator;

use crate::users;

/// The API of the configuration, with every version of its routes: a file and its folder for each, `v1.rs`, `v2.rs`...
///
/// # Errors
///
/// When the database of `STORAGE_DRIVER=database` cannot be opened, or a route can never answer as it is written.
pub async fn api(config: Config) -> Result<Api, Box<dyn Error>> {
    let storage = open(&config).await?;

    Ok(App::new(config)
        // GET /ready tells a load balancer whether the storage answers.
        .ready(&storage)
        // Each client, by its IP address, makes 60 requests a minute at most: 429 with Retry-After beyond.
        .layer(Throttle::new(60, Duration::from_mins(1)))
        .version(1, v1::routes(&storage))
        .build()?)
}

/// The migrations of the database, which the binary holds.
#[must_use]
pub fn migrations() -> Migrator {
    sqlx::migrate!("database/migrations")
}

/// Fills the tables for development: `cargo run --bin orbel -- db seed`. Each domain adds its own rows.
///
/// # Errors
///
/// When the tables cannot be opened, or already hold these rows.
pub async fn seed(config: Config) -> Result<(), Box<dyn Error>> {
    let storage = open(&config).await?;

    Ok(users::seed(&users::service(&storage)).await?)
}

/// Opens the tables. A database first applies its new migrations.
async fn open(config: &Config) -> Result<Storage, StorageError> {
    let storage = Storage::open(config).await?;

    if let Storage::Database(database) = &storage {
        database.migrate(&migrations()).await?;
    }

    Ok(storage)
}
