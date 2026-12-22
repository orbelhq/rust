use std::error::Error;
use std::time::Duration;

use orbel::{Api, App, Config, Router, Storage, StorageError, Throttle};
use sqlx::migrate::Migrator;

use crate::context::Context;
use crate::database::seeds;

/// Version 1 of the API, served under `/v1`: the routes of each domain, one line each.
///
/// The endpoints of a domain are in its interface layer, such as `src/users/interface/routes.rs`.
const V1: &[fn(&Context) -> Router] = &[crate::users::routes];

/// The API of the configuration, with its middlewares and every version of its routes.
///
/// # Errors
///
/// When the database of `STORAGE_DRIVER=database` cannot be opened, or a route can never answer as it is written.
pub async fn api(config: Config) -> Result<Api, Box<dyn Error>> {
    let storage = open(&config).await?;
    let context = Context { config, storage };

    Ok(App::new(context.config.clone())
        // GET /ready tells a load balancer whether the storage answers.
        .ready(&context.storage)
        // Each client, by its IP address, makes 60 requests a minute at most: 429 with Retry-After beyond.
        .layer(Throttle::new(60, Duration::from_mins(1)))
        .version(1, served(V1, &context))
        .build()?)
}

/// The routes of the domains of a version.
fn served(domains: &[fn(&Context) -> Router], context: &Context) -> Router {
    domains.iter().fold(Router::new(), |router, routes| router.merge(routes(context)))
}

/// The migrations of the database, which the binary holds.
#[must_use]
pub fn migrations() -> Migrator {
    sqlx::migrate!("database/migrations")
}

/// Fills the tables for development: `cargo run --bin orbel -- db seed`. Each domain has its own rows.
///
/// # Errors
///
/// When the tables cannot be opened, or already hold these rows.
pub async fn seed(config: Config) -> Result<(), Box<dyn Error>> {
    let storage = open(&config).await?;

    Ok(seeds::users::seed(&crate::users::service(&storage)).await?)
}

/// Opens the tables. A database first applies its new migrations.
async fn open(config: &Config) -> Result<Storage, StorageError> {
    let storage = Storage::open(config).await?;

    if let Storage::Database(database) = &storage {
        database.migrate(&migrations()).await?;
    }

    Ok(storage)
}
