use std::error::Error;
use std::time::Duration;

use orbel::{Api, App, Config, Router, Secret, Throttle};
use sqlx::SqlitePool;

use crate::database;
use crate::users::{self, Users};

/// The API of the configuration, with every version of its routes.
///
/// # Errors
///
/// When `DATABASE_URL` is missing, its database cannot be opened, or a route can never answer as it is written.
pub async fn api(config: Config) -> Result<Api, Box<dyn Error>> {
    let url = config.database_url.as_ref().map(Secret::expose).ok_or("DATABASE_URL is missing")?;
    let pool = database::open(url).await?;

    Ok(App::new(config)
        .info("My API", env!("CARGO_PKG_VERSION"))
        // Each client, by its IP address, makes 60 requests a minute at most: 429 with Retry-After beyond.
        .middleware(Throttle::new(60, Duration::from_mins(1)))
        .version(1, first_version(pool))
        .build()?)
}

/// Version 1, served under `/v1`: one line for each domain.
fn first_version(pool: SqlitePool) -> Router<()> {
    Router::new(()).nest("/users", users::routes(Users::new(pool)))
}
