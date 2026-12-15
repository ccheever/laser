#!/bin/bash
set -eu
mkdir -p "$d/integrated/layout" "$d/integrated/text"
cd "$d/integrated"
for crate in layout/api layout/unit text/engine text/tables text/typeset text/coretext; do
    mkdir -p "$crate"
    cp -R "$RUST_TREE/$crate/." "$crate/"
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
cmp text/typeset/tests/boundary.rs "$RUST_TREE/text/typeset/tests/boundary.rs"
cp "$src/oracle/adapter/Cargo.lock" .
rustc --edition 2021 -O --crate-type rlib --crate-name laser_typeset "$K_ABI/typeset.rs" -Lnative="$K_ABI" -lstatic=typeset --out-dir "$K_ABI"
suite() {
    echo "RUN cargo test $*"
    cargo test "$@"
}
export RUSTFLAGS="-Ldependency=$K_ABI --extern laser_typeset=$K_ABI/liblaser_typeset.rlib"
suite --offline --locked --release -p exact-text-typeset --test boundary
if rustc --print cfg | grep -qx 'target_vendor="apple"'; then
    suite --offline --locked --release -p exact-text-coretext --test adapter
    suite --offline --locked --release -p exact-text-coretext --test law
else
    echo "NOT RUN exact-text-coretext adapter (Apple only)"
    echo "NOT RUN exact-text-coretext law (Apple only)"
fi
