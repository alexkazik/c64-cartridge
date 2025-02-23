#!/bin/bash

TOOLCHAIN=${1:-+nightly}
echo Using toolchain $TOOLCHAIN

# abort on error
set -e

# print trace
set -x

# builds (all, nothing)
cargo $TOOLCHAIN build --release --all-features --tests
cargo $TOOLCHAIN build --release --no-default-features --tests

# clippy (all, nothing)
cargo $TOOLCHAIN clippy --release --all-features --tests -- -D warnings
cargo $TOOLCHAIN clippy --release --no-default-features --tests -- -D warnings

# update formatting
cargo $TOOLCHAIN fmt --all

# update readme
cargo rdme --force

# create docs
if test "$TOOLCHAIN" = "+nightly"
then
  RUSTDOCFLAGS="--cfg docsrs" cargo +nightly doc
else
  echo "Skipping 'cargo doc' with doc_cfg since it's only available on nightly"
fi

# tests (all, nothing)
cargo $TOOLCHAIN test --release --all-features -- --include-ignored
cargo $TOOLCHAIN test --release --no-default-features -- --include-ignored
