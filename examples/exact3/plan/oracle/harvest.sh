#!/usr/bin/env bash
export PLAN_SRC="$(cd "$(dirname "$0")/.." && pwd)"
source "$PLAN_SRC/oracle/setup.sh"
src="$PLAN_SRC"
work="$1"
cd "$RUST_TREE"
cargo build --offline --locked --release -p exact-plan
compiler=$(rustup which rustc)
release="$CARGO_TARGET_DIR/release"
deps=()
while IFS= read -r dir; do
    deps+=(-L "dependency=$dir")
done < <(find "$release" -name '*.rlib' -exec dirname {} \; | sort -u)
cd "$work"
cp "$src"/oracle/{entry,read,store}.rs .
ln -s "$RUST_TREE/plan/src/pool.rs" pinned.rs
for part in entry read store; do
    "$compiler" --edition=2021 --cfg test -C opt-level=3 -C panic=abort -C codegen-units=1 "$part.rs" --extern "exact_plan=$release/libexact_plan.rlib" "${deps[@]}" -o "harvest-$part"
    "./harvest-$part"
done
