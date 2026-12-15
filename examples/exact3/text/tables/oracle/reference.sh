#!/bin/bash
set -eu
# Reuse the original manifest and source, isolating this dependency-free
# crate from unrelated git dependencies of the larger Cargo workspace.
work="$TMPDIR/reference"
mkdir -p "$work/tables"
cd "$work"
for item in Cargo.toml src tests; do
    if [[ ! -L tables/$item ]]; then
        ln -s "$RUST_TREE/text/tables/$item" "tables/$item"
    fi
done
{
    printf '[workspace]\nmembers = ["tables"]\nresolver = "2"\n'
    sed -n '/^\[workspace.package\]/,/^$/p; /^\[profile.release\]/,/^$/p' "$RUST_TREE/Cargo.toml"
} > Cargo.toml
cargo generate-lockfile --offline
cargo test --offline --locked --release -p exact-text-tables -- --nocapture
cargo build --offline --locked --release -p exact-text-tables
