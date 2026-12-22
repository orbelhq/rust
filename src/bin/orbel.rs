//! The commands of the project: `cargo run --bin orbel -- routes`, or `--help` for the list.

use std::process::ExitCode;

use orbel_console::Console;

#[tokio::main]
async fn main() -> ExitCode {
    Console::new(app::api).migrations(app::migrations()).seed(app::seed).run(std::env::args_os()).await
}
