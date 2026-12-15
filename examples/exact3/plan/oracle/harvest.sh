#!/usr/bin/env bash
source /home/ccheever/k-port/lanes/plan-lead/lane-env.sh
set -euo pipefail
export TMPDIR="$LANE_ROOT/scratch"
src="$LANE_ROOT/laser/examples/exact3/plan"
work="$1"
cd "$LANE_ROOT/rust"
cargo build --offline --locked --release -p exact-plan
compiler=$(rustup which rustc)
release="$CARGO_TARGET_DIR/release"
deps=()
while IFS= read -r dir; do
    deps+=(-L "dependency=$dir")
done < <(find "$release" -name '*.rlib' -printf '%h\n' | sort -u)
cd "$work"
cp "$src"/oracle/{entry,read,store}.rs .
ln -s "$LANE_ROOT/rust/plan/src/pool.rs" pinned.rs
for part in entry read store; do
    "$compiler" --edition=2021 --cfg test -C opt-level=3 -C panic=abort -C codegen-units=1 "$part.rs" --extern "exact_plan=$release/libexact_plan.rlib" "${deps[@]}" -o "harvest-$part"
    "./harvest-$part"
done
