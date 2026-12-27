# Contributing to the Orbel Rust skeleton

Thank you for helping. This repository is the starting point of an Orbel project: every file is an example to copy, and
it holds no framework code. The rules and the review process are those of the core: read
[its contributing guide](https://github.com/orbelhq/rust-framework/blob/1.x/CONTRIBUTING.md).

## Your first contribution

You need no access to the organization: work on your own fork.

```bash
# 1. Fork orbelhq/rust on GitHub, then:
git clone https://github.com/<you>/rust.git && cd rust
git remote add upstream https://github.com/orbelhq/rust.git
git switch -c fix/users-example upstream/1.x   # one branch per change, from the default branch

# 2. Install the git hooks once, work, then check
cargo xtask hooks
cargo xtask check

# 3. One commit, then open the pull request against 1.x
git commit -m "fix(users): answer 404 for a deleted user"
git push -u origin fix/users-example
```

## Before you code

- Read [AGENTS.md](AGENTS.md): it says where code goes and the limits it keeps.
- Bug: open an issue on [orbelhq/php-framework](https://github.com/orbelhq/php-framework/issues), the tracker of every
  Orbel repository, and say that the Rust skeleton is concerned.
- A feature of the framework goes to [the core](https://github.com/orbelhq/rust-framework), not here.

## Definition of done

- `cargo xtask check` passes.
- Tests cover the change.
- `CHANGELOG.md` is updated under `Unreleased`.
- One commit, following [Conventional Commits](https://www.conventionalcommits.org/). A code owner reviews it, then it is
  merged by squash.
