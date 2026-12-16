#!/bin/bash
set -euo pipefail
export CARGO_PROFILE_RELEASE_LTO=false
# Capture tools before putting the compiler shim on PATH.
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export HOST_CLANG="${HOST_CLANG:-$(command -v clang)}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd)"
export LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd)"
cd "$(dirname "$0")"
export here="$PWD" dir="$CARGO_TARGET_DIR/spatial-run"
mkdir -p "$dir"
export TMPDIR="$dir" PATH="$PWD/oracle:$PATH" LASER_WASM_CC="$PWD/oracle/clang"
snapshots=(../../base/snapshot/[0-9][0-9][0-9])
latest=${snapshots[${#snapshots[@]}-1]}
for file in text number; do
  cmp "vendor/base/$file.lsrk" "$latest/$file.lsrk"
  echo "vendor/base/$file.lsrk matches $latest"
done
python3 oracle/base.py >"$dir/base.lsrk"
# rustup carries an lld driver on hosts with no standalone wasm-ld.
if ! command -v wasm-ld >/dev/null; then
  ld_dir="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | awk '/^host:/ {print $2}')/bin/gcc-ld"
  test -x "$ld_dir/wasm-ld" || { echo "Missing wasm-ld including Rust toolchain fallback" >&2; exit 1; }
  export PATH="$PATH:$ld_dir"
fi
export K_BINDINGS="$dir/abi/spatial.rs"
if [[ ${1:-} == k-only ]]; then
  bash -eu -o pipefail oracle/aabb.sh k-only
  mkdir -p "$dir/standalone"
  cat "$dir/base.lsrk" $(cat modules) laws.lsrk >"$dir/standalone/spatial.lsrk"
  python3 oracle/audit.py "$dir/standalone" spatial
  "$LASER" build "$dir/standalone/spatial.lsrk" --lean --release --target=native64 --emit-abi "$dir/standalone/abi" --static-lib "$dir/standalone/libspatial.a"
  exit
fi
export RUST_TREE="${RUST_TREE:?Set RUST_TREE to the Exact3 reference checkout}"
export RUST_TREE="$(cd "$RUST_TREE" && pwd)"
export K_PIN="${K_PIN:-${LASER_PIN:?Set K_PIN or LASER_PIN to the compiler revision}}"
rustc --version >"$dir/rustc-version"
grep -q '^rustc 1\.100\.1 ' "$dir/rustc-version"
source oracle/rust.sh >"$dir/harvest.log"
cat "$dir/harvest.log"
bash -eu -o pipefail oracle/aabb.sh
python3 oracle/aabb_sweep.py
src="$dir/spatial.lsrk"
cat "$dir/base.lsrk" $(cat modules) >"$src"
"$LASER" verify "$src" --lean --target=native64 --json >"$dir/verification.json"
"$LASER" build "$src" --lean --release --target=native64 --emit-abi "$dir/abi" --static-lib "$dir/libspatial.a" --json >"$dir/native.json"
driver=main
if [[ ${1:-} == bench ]]; then driver=bench; fi
(cd "$RUST_TREE/game"; rustc --edition 2021 -O -C overflow-checks=yes "${deps[@]}" "$here/oracle/$driver.rs" -L "native=$dir" -l static=spatial -o "$dir/$driver")
if [[ $driver == bench ]]; then
  if [[ $(uname -s) == Darwin ]]; then command time -l "$dir/bench"
  else command time -v "$dir/bench"; fi
  exit
fi
"$dir/main" "$dir/vectors" | tee "$dir/oracle.log"
bash -eu -o pipefail oracle/generated.sh
source oracle/examples.sh
source oracle/rounds.sh
source oracle/front.sh
source oracle/policy.sh
bash -eu -o pipefail oracle/contacts.sh
source oracle/exact.sh
source oracle/meter.sh
bash -eu -o pipefail oracle/graph_store.sh
source oracle/pages.sh
bash -eu -o pipefail oracle/table.sh
source oracle/large.sh
bash -eu -o pipefail oracle/fallback.sh
bash -eu -o pipefail oracle/selection.sh
bash -eu -o pipefail oracle/caller.sh
source oracle/swarm.sh
bash -eu -o pipefail oracle/runs.sh
bash -eu -o pipefail oracle/run_native.sh
bash -eu -o pipefail oracle/run_mutate.sh
python3 oracle/replay.py "$dir/vectors" queries >"$dir/vectors.lsrk"
cat oracle/graph.lsrk >"$dir/graph-test.lsrk"
python3 oracle/replay.py "$dir/vectors" graph >>"$dir/graph-test.lsrk"
# Split disjoint worlds between two workers. Two more replay the script.
for part in 0 1; do
  cat "$src" oracle/replay.lsrk >"$dir/group$part.lsrk"
  if [[ $part == 0 ]]; then cat "$dir/graph-test.lsrk" >>"$dir/group$part.lsrk"; fi
  awk -v part="$part" 'int((NR-1)/3)%2 == part' "$dir/vectors.lsrk" >>"$dir/group$part.lsrk"
  "$LASER" test "$dir/group$part.lsrk" --target=native64 >"$dir/group$part.log" 2>&1 &
  workers[$part]=$!
done
bash -eu -o pipefail oracle/digest.sh &
workers[2]=$!
failed=0
for pid in "${workers[@]}"; do wait "$pid" || failed=1; done
cat "$dir/group0.log" "$dir/group1.log" | tee "$dir/replay.log"
if [[ $failed != 0 ]]; then exit 1; fi
bash -eu -o pipefail oracle/extra.sh &
supplement=$!
status=0
bash -eu -o pipefail oracle/portable.sh && bash -eu -o pipefail oracle/mutations.sh || status=1
wait "$supplement" || status=1
if [[ $status != 0 ]]; then exit 1; fi
bash -eu -o pipefail oracle/turn.sh spatial
bash -eu -o pipefail oracle/integrate.sh 2>&1 | tee "$dir/integration.log"
python3 oracle/audit.py "$dir" spatial examples runs group0 group1 digest ticks0 ticks1 portable additional narrow persistent table_check rounds_check front_check policy_check swarm_check exact_check meter_check selection_check
source oracle/layer_cases.sh
bash -eu -o pipefail oracle/sqrt.sh
cat "$dir/base.lsrk" $(cat modules) laws.lsrk roots.lsrk oracle/boundaries.lsrk >"$dir/boundaries.lsrk"
"$LASER" test "$dir/boundaries.lsrk" --target=native64 2>&1 | tee "$dir/boundaries.log"
python3 oracle/audit.py "$dir" boundaries
sed 's/if kind==3: edge=/if kind!=3: edge=/' "$dir/boundaries.lsrk" >"$dir/cycle_mutant.lsrk"
if "$LASER" test "$dir/cycle_mutant.lsrk" >"$dir/cycle_mutant.log" 2>&1; then exit 1; fi
grep 'FAIL test_space_root_schedule' "$dir/cycle_mutant.log"
bash -eu -o pipefail oracle/refused_query.sh
python3 oracle/sweep_record.py
python3 oracle/evidence.py "$dir"
