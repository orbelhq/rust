#!/bin/sh
# Checks each folder of examples/ as a project of its own: this one, with the files of the example over it.
# For the repository orbelhq/rust only: a project made from it deletes examples/ and this script.
# `sh scripts/examples.sh fast` runs the format, the strict rules and clippy, then the tests.
set -eu

task=${1:-check}

# One folder for the builds of every example: the dependencies are the same.
CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$(pwd)/target/examples}
export CARGO_TARGET_DIR

for example in examples/*/; do
	project=$(mktemp -d)
	printf '\n%s\n' "$example"
	git ls-files --cached --others --exclude-standard | grep -v '^examples/' | tar -cf - -T - | tar -xf - -C "$project"
	cp -R "$example." "$project"
	(
		cd "$project"
		git init --quiet
		# The orders give their own ids, and the text of their errors.
		[ "$example" != examples/layered/ ] || cargo add --quiet uuid thiserror --features uuid/v4
		cargo xtask "$task"
		[ "$task" = check ] || cargo test --quiet --workspace --all-features
	)
	rm -rf "$project"
done
