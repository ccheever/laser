#!/usr/bin/env bash
source /home/ccheever/k-port/lanes/plan-lead/lane-env.sh
set -euo pipefail
export TMPDIR="$LANE_ROOT/scratch"
src="$LANE_ROOT/laser/examples/exact3/plan"
work=$(mktemp -d "$TMPDIR/plan.XXXXXXXX")
echo "Output in $work"
cd "$LANE_ROOT/rust"
cargo build --offline --locked --release -p exact-plan
compiler=$(rustup which rustc)
release="$CARGO_TARGET_DIR/release"
deps=()
while IFS= read -r dir; do
    deps+=(-L "dependency=$dir")
done < <(find "$release" -name '*.rlib' -printf '%h\n' | sort -u)
cd "$work"
cat "$src"/entry.lsrk "$src"/oracle/entry_test.lsrk >entry.lsrk
"$LASER" test entry.lsrk --target=native64
"$LASER" verify entry.lsrk --lean --target=native64 --json >entry.json
"$LASER" build entry.lsrk --release --lean --target=native64 --emit-abi abi --static-lib libentry.a
"$LASER" build entry.lsrk --release --lean --target=wasm32 -o entry.wasm
export PLAN_BINDINGS="$work/abi/entry.rs"
"$compiler" --edition=2021 -C opt-level=3 -C panic=abort -C codegen-units=1 "$src/oracle/entry.rs" --extern "exact_plan=$release/libexact_plan.rlib" "${deps[@]}" -L . -l static=entry -o entry
./entry | tee entry.log
node "$src/oracle/wasm.js" entry.wasm entry.bin
sed 's/if i==0: return false/if i==0: return true/' entry.lsrk >entry_bad.lsrk
if "$LASER" test entry_bad.lsrk --target=native64 >entry_bad.log 2>&1; then
    echo 'entry mutation survived' >&2
    exit 1
fi
grep -q "FAIL test_plan_entry_identifier" entry_bad.log
cat entry_bad.log
