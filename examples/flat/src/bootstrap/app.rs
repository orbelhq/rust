use std::time::Duration;

use orbel::{App, Throttle};

use crate::database::seeds;

/// What the project adds to Orbel, for every domain: the middlewares, the first one outermost, the migrations and the
/// seeds.
pub(crate) fn configure(app: App) -> App {
    // Each client, by its IP address, makes 60 requests a minute at most: 429 with Retry-After beyond.
    app.layer(Throttle::new(60, Duration::from_mins(1)))
        .migrations(sqlx::migrate!("src/database/migrations"))
        .seeds(seeds::users)
}
