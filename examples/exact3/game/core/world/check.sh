#!/bin/bash
set -euo pipefail
# The oracle links Cargo-produced rlibs in separate rustc invocations.
export CARGO_PROFILE_RELEASE_LTO=false
# The unmodified game registration test checks its Bun version.
if [[ -x ${HOME:-}/.bun-1.4.5/bin/bun ]]; then
    export PATH="$HOME/.bun-1.4.5/bin:$PATH"
fi
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
: "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}" "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${RUST_TREE:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(realpath "$CARGO_TARGET_DIR")" LASER_CACHE_DIR="$(realpath "$LASER_CACHE_DIR")"
export RUST_TREE="$(realpath "$RUST_TREE")" PYTHONDONTWRITEBYTECODE=1
out=$(mktemp -d "$CARGO_TARGET_DIR/core_world.XXXXXXXX")
export TMPDIR="$out" GC_WORLD_RUN="$out"
echo "World results in $out"
cd "$out"
source "$here/../oracle/compiler.sh"
record_compiler
bash "$here/oracle/record.sh" "$out"
bash "$here/oracle/stage_frames/check.sh" "$out"
bash "$here/oracle/generated/check.sh" "$out"
bash "$here/oracle/transform/check.sh" "$out"
bash "$here/oracle/dense/check.sh" "$out"
bash "$here/oracle/order/check.sh" "$out"
bash "$here/oracle/permuted/check.sh" "$out"
bash "$here/oracle/diagnostics/check.sh" "$out"
bash "$here/oracle/attribution/check.sh" "$out"
bash "$here/oracle/emission/check.sh" "$out"
bash "$here/oracle/resource_text/check.sh" "$out"
bash "$here/oracle/missing/check.sh" "$out"
bash "$here/oracle/pending_breaks/check.sh" "$out"
bash "$here/oracle/break_pages/check.sh" "$out"
bash "$here/oracle/ordinals/check.sh" "$out"
bash "$here/oracle/propagation/check.sh" "$out"
bash "$here/oracle/epochs/check.sh" "$out"
bash "$here/oracle/clone_failure/check.sh" "$out"
bash "$here/oracle/cells/check.sh" "$out"
bash "$here/oracle/seals/check.sh" "$out"
bash "$here/oracle/staging_keys/check.sh" "$out"
bash "$here/oracle/interrupt/check.sh" "$out"
bash "$here/oracle/ordinary/check.sh" "$out"
bash "$here/oracle/readers/check.sh" "$out"
bash "$here/oracle/checkpoints/check.sh" "$out"
bash "$here/oracle/fallback/check.sh" "$out"
bash "$here/oracle/cow/check.sh" "$out"
bash "$here/oracle/entities/check.sh" "$out"
bash "$here/oracle/notes/check.sh" "$out"
bash "$here/oracle/ergonomics/check.sh" "$out"
bash "$here/oracle/guards/check.sh" "$out"
bash "$here/oracle/page_reason/check.sh" "$out"
bash "$here/oracle/anchors/check.sh" "$out"
bash "$here/oracle/transform_guard/check.sh" "$out"
bash "$here/oracle/drift/check.sh" "$out"
bash "$here/oracle/owned/check.sh" "$out"
bash "$here/oracle/maps/check.sh" "$out"
bash "$here/oracle/capabilities/check.sh" "$out"
bash "$here/oracle/construct/check.sh" "$out"
bash "$here/oracle/difference/check.sh" "$out"
bash "$here/oracle/callbacks/record.sh" "$out"
cmp callbacks/callbacks.txt "$here/oracle/callbacks/callbacks.txt"
python3 "$here/oracle/callbacks/vectors.py"
"$LASER" test callback_tests.lsrk --target=native64 | tee callbacks/tests.log
"$LASER" build callbacks.lsrk --lean --release --target=wasm32 -o callbacks.wasm
python3 "$here/oracle/sweep.py" "$here/oracle/mutate.py" callbacks -- callback_tests.lsrk "$here/check.sh" | tee callbacks/mutations.log
cmp staging.txt "$here/oracle/staging.txt"
bash "$here/oracle/lending/record.sh" "$out"
cmp lending.txt "$here/oracle/lending/lending.txt"
python3 "$here/oracle/lending/assemble.py"
bash "$here/oracle/resources/record.sh" "$out"
bash "$here/oracle/string_resources/check.sh" "$out"
cmp boundary.txt "$here/oracle/resources/boundary.txt"
python3 "$here/oracle/resources/assemble.py"
mkdir guard_owner
(
    cd guard_owner
    python3 "$here/oracle/resources/session.py"
)
bash "$here/oracle/scratch/record.sh" "$out"
python3 "$here/oracle/scratch/vectors.py"
mkdir scratch_owner
(
    cd scratch_owner
    python3 "$here/oracle/scratch/owner_vectors.py"
    python3 "$here/oracle/scratch/session.py"
)
bash "$here/oracle/hash/check.sh" "$out"
bash "$here/oracle/restore/check.sh" "$out"
bash "$here/oracle/columns/check.sh" "$out"
bash "$here/oracle/fixed_rows/check.sh" "$out"
bash "$here/oracle/text_rows/check.sh" "$out"
bash "$here/oracle/proof/check.sh" "$out"
bash "$here/oracle/scratch_restore/check.sh" "$out"
bash "$here/oracle/scratch_edges/check.sh" "$out"
bash "$here/oracle/writes/check.sh" "$out"
bash "$here/oracle/directory/check.sh" "$out"
python3 "$here/oracle/assemble.py"
"$LASER" test tests.lsrk --target=native64 | tee tests.log
"$LASER" test res_tests.lsrk --target=native64 | tee res-tests.log
"$LASER" test lend_tests.lsrk --target=native64 | tee lend-tests.log
python3 "$here/oracle/sweep.py" "$here/oracle/lending/mutate.py" -- lend_tests.lsrk "$here/check.sh" | tee lend-mutants.log
python3 "$here/oracle/sweep.py" "$here/oracle/resources/mutate.py" -- res_tests.lsrk "$here/check.sh" | tee res-mutants.log
python3 "$here/oracle/sweep.py" "$here/oracle/mutate.py" -- tests.lsrk "$here/check.sh" | tee mutations.log
for target in native64 wasm32; do
    "$LASER" verify joined.lsrk --lean --target="$target" --json > "$target.json"
done
"$LASER" build joined.lsrk --lean --release --target=native64 --emit-abi combined --static-lib libjoined.a > build.log
"$LASER" build joined.lsrk --lean --release --target=wasm32 -o joined.wasm
"$LASER" build driver.lsrk --lean --release --target=wasm32 -o driver.wasm
"$LASER" build res_driver.lsrk --lean --release --target=wasm32 -o res_driver.wasm
"$LASER" build lend_driver.lsrk --lean --release --target=wasm32 -o lend_driver.wasm
node "$here/oracle/wasm.mjs" | tee wasm.log
export GC_ROOT="$(cd "$here/.." && pwd -P)"
bash "$GC_ROOT/oracle/adapter/test.sh" "$out"
bash "$here/oracle/resources/adapter.sh" "$out"
verify_compiler
python3 "$here/oracle/evidence.py"
python3 "$here/oracle/claims.py"
