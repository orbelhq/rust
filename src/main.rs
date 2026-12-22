//! The API: `cargo run`, or `cargo build --release` for a single binary.

use std::error::Error;
use std::io::{IsTerminal, stdout};
use std::path::Path;

use orbel::Config;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let config = Config::load(Path::new(".env"))?;
    // A file or a collector of logs takes no colours.
    tracing_subscriber::fmt().with_max_level(config.log_level).with_ansi(stdout().is_terminal()).init();

    Ok(app::api(config).await?.run().await?)
}
