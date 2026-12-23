use orbel::{App, Config};

use super::app::app;
use crate::database::seeds;
use crate::users;

/// The API: the domains of each version, served under `/v1`, then the seeds.
#[must_use]
pub fn api(config: Config) -> App {
    app(config).version(1, users::routes).seeds(seeds::users)
}
