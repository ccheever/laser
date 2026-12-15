#!/bin/bash
set -eu
mkdir -p "$d/integrated/layout" "$d/integrated/text"
cd "$d/integrated"
for crate in layout/api layout/unit text/engine text/tables text/balance layout/block layout/grid layout/flex layout/columns layout/shapes; do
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
cp "$src/oracle/adapter/lib.rs" text/balance/src/lib.rs
sed -n '/^#\[cfg(test)\]/,$p' "$RUST_TREE/text/balance/src/lib.rs" >> text/balance/src/lib.rs
cp "$src/oracle/adapter/Cargo.lock" .
rustc --edition 2021 -O --crate-type rlib --crate-name laser_balance "$K_ABI/balance.rs" -Lnative="$K_ABI" -lstatic=balance --out-dir "$K_ABI"
suite() {
    echo "RUN cargo test $*"
    cargo test "$@"
}
export RUSTFLAGS="-Ldependency=$K_ABI --extern laser_balance=$K_ABI/liblaser_balance.rlib"
suite --offline --locked --release -p exact-text-balance --lib
suite --offline --locked --release -p exact-layout-block --test end_to_end_reuse_and_receipts
mkdir -p text/balance/tests
cp "$src/oracle/wide.rs" text/balance/tests/audit.rs
suite --offline --locked --release -p exact-text-balance --test audit
