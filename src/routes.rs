use std::time::Duration;

use orbel::{Api, App, Config, RouteError, Router, Throttle};

use crate::users::{self, Users};

/// The API of the configuration, with every version of its routes.
///
/// # Errors
///
/// The first route that can never answer as it is written.
pub fn api(config: Config) -> Result<Api, RouteError> {
    App::new(config)
        // Each client, by its IP address, makes 60 requests a minute at most: 429 with Retry-After beyond.
        .middleware(Throttle::new(60, Duration::from_mins(1)))
        .version(1, first_version())
        .build()
}

/// Version 1, served under `/v1`: one line for each domain.
fn first_version() -> Router<()> {
    Router::new(()).nest("/users", users::routes(Users::default()))
}
