use orbel::{App, Config};

use super::app::app;

/// The API: the domains of each version, served under `/v1`, that `cargo orbel make resource` adds, then the seeds.
#[must_use]
pub fn api(config: Config) -> App {
    app(config)
}
