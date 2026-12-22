mod v1;

use std::error::Error;
use std::time::Duration;

use orbel::{Api, App, Config, Storage, StorageError, Throttle};

/// The API of the configuration, with every version of its routes: a file for each, `v1.rs`, `v2.rs`...
///
/// # Errors
///
/// When the database of `STORAGE_DRIVER=database` cannot be opened, or a route can never answer as it is written.
pub async fn api(config: Config) -> Result<Api, Box<dyn Error>> {
    let storage = open(&config).await?;

    Ok(App::new(config)
        // Each client, by its IP address, makes 60 requests a minute at most: 429 with Retry-After beyond.
        .layer(Throttle::new(60, Duration::from_mins(1)))
        .version(1, v1::routes(&storage))
        .build()?)
}

/// Opens the tables. A database first applies its new migrations, which the binary holds.
async fn open(config: &Config) -> Result<Storage, StorageError> {
    let storage = Storage::open(config).await?;

    if let Storage::Database(database) = &storage {
        database.migrate(&sqlx::migrate!("database/migrations")).await?;
    }

    Ok(storage)
}
