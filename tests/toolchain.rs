//! The version of Rust, which two files name.

use std::error::Error;
use std::fs;

/// The image builds the API with its own compiler: it must be the one that the checks ran on.
#[test]
fn builds_the_image_with_the_rust_of_the_project() -> Result<(), Box<dyn Error + Send + Sync>> {
    let toolchain = fs::read_to_string("rust-toolchain.toml")?;
    let version = toolchain.split('"').nth(1).ok_or("no channel")?;
    let dockerfile = fs::read_to_string("Dockerfile")?;
    let image = dockerfile.lines().find(|line| line.starts_with("FROM rust:")).ok_or("no image of Rust")?;

    assert!(image.starts_with(&format!("FROM rust:{version}-")), "{image} has not the Rust {version}");
    Ok(())
}
