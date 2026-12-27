use std::time::Duration;

use orbel::{App, Config, Throttle};

/// What every domain shares: the middlewares, the first one outermost, and the migrations.
pub(super) fn app(config: Config) -> App {
    App::new(config)
        // Each client, by its IP address, makes 60 requests a minute at most: 429 with Retry-After beyond.
        .layer(Throttle::new(60, Duration::from_mins(1)))
        .migrations(sqlx::migrate!("src/database/migrations"))
}
