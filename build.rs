//! Builds the API again when a migration is added: the binary embeds them.

use std::io::{self, Write};

fn main() -> io::Result<()> {
    writeln!(io::stdout(), "cargo::rerun-if-changed=src/database/migrations")
}
