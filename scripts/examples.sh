#!/bin/sh
# Checks each folder of examples/ as a project of its own: this one, with the files of the example over it.
# For the repository orbelhq/rust only: a project made from it deletes examples/ and this script.
set -eu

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
		# The orders give their own ids.
		[ "$example" != examples/layered/ ] || cargo add --quiet uuid --features v4
		cargo xtask check
	)
	rm -rf "$project"
done
