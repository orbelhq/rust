//! Builds the API again when a file is added: the binary embeds the migrations, and Orbel finds the domains.

use std::io::{self, Write};

fn main() -> io::Result<()> {
    writeln!(io::stdout(), "cargo::rerun-if-changed=src")
}
