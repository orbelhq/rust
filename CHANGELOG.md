# Changelog

All notable changes to this project are documented in this file. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project follows
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Crate `app` (no domain yet) and `cargo xtask`, which runs `orbel-check` from the Orbel core at a pinned
  revision: rustfmt, strict rules, clippy, rustdoc, tests with 100 % line coverage, doctests and cargo audit; the
  same command in the git hooks and in CI.
