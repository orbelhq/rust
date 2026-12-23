//! The commands of the project: `cargo orbel routes`, or `cargo orbel` for the list.

use std::process::ExitCode;

use orbel_console::Console;

#[tokio::main]
async fn main() -> ExitCode {
    Console::new(app::api).run().await
}
