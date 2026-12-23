//! The API: `cargo run`, or `cargo build --release` for a single binary.

use std::error::Error;
use std::path::Path;

use orbel::Config;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let config = Config::load(Path::new(".env"))?;

    app::api(config).run().await
}
