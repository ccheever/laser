#!/bin/bash
set -eu
source "${LANE_ROOT:?}/lane-env.sh"
src="$LANE_ROOT/laser/examples/exact3/text/typeset"
source "$src/oracle/env.sh" typeset
mkdir -p "$d/integrated/layout" "$d/integrated/text"
cd "$d/integrated"
for crate in layout/api layout/unit text/engine text/tables text/typeset text/coretext; do
    if [ ! -d "$crate" ]; then cp -R "$LANE_ROOT/rust/$crate" "$crate"; fi
done
cat >Cargo.toml <<'TOML'
[workspace]
members=["layout/*","text/*"]
resolver="2"
[workspace.package]
edition="2021"
version="0.1.0"
license="MIT"
TOML
cp "$src/oracle/adapter/"*.rs text/typeset/src/
cmp text/typeset/tests/boundary.rs "$LANE_ROOT/rust/text/typeset/tests/boundary.rs"
cp "$src/oracle/adapter/Cargo.lock" .
rustc --edition 2021 -O --crate-type rlib --crate-name laser_typeset "$K_ABI/typeset.rs" -Lnative="$K_ABI" -lstatic=typeset --out-dir "$K_ABI"
export RUSTFLAGS="-Ldependency=$K_ABI --extern laser_typeset=$K_ABI/liblaser_typeset.rlib"
cargo test --offline --locked --release -p exact-text-typeset --test boundary
cargo test --offline --locked --release -p exact-text-coretext --test adapter
cargo test --offline --locked --release -p exact-text-coretext --test law
