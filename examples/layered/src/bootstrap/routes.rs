use orbel::{App, Config};

use super::app::app;
use crate::orders;

/// The API: the domains of each version, served under `/v1`.
#[must_use]
pub fn api(config: Config) -> App {
    app(config).version(1, orders::routes)
}
