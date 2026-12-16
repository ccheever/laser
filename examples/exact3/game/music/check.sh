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
export here="$PWD" dir="$CARGO_TARGET_DIR/music-run"
mkdir -p "$dir"
export TMPDIR="$dir" PATH="$PWD/oracle:$PATH" LASER_WASM_CC="$PWD/oracle/clang"
# rustup carries an lld driver on hosts with no standalone wasm-ld.
if ! command -v wasm-ld >/dev/null; then
  ld_dir="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | awk '/^host:/ {print $2}')/bin/gcc-ld"
  test -x "$ld_dir/wasm-ld" || { echo "Missing wasm-ld including Rust toolchain fallback" >&2; exit 1; }
  export PATH="$PATH:$ld_dir"
fi
export K_BINDINGS="$dir/abi/music.rs"
if [[ ${1:-} == k-only ]]; then
  mkdir -p "$dir/standalone"
  cat types.lsrk tick.lsrk exm1.lsrk stream.lsrk schedule.lsrk track.lsrk layers.lsrk session.lsrk vendor/math/types.lsrk vendor/math/turn.lsrk owned.lsrk >"$dir/standalone/music.lsrk"
  python3 oracle/audit.py "$dir/standalone" music
  "$LASER" build "$dir/standalone/music.lsrk" --lean --release --target=native64 --emit-abi "$dir/standalone/abi" --static-lib "$dir/standalone/libmusic.a"
  exit
fi
export RUST_TREE="${RUST_TREE:?Set RUST_TREE to the Exact3 reference checkout}"
export RUST_TREE="$(cd "$RUST_TREE" && pwd)"
export K_PIN="${K_PIN:-${LASER_PIN:?Set K_PIN or LASER_PIN to the compiler revision}}"
rustc --version >"$dir/rustc-version"
grep -q '^rustc 1\.100\.1 ' "$dir/rustc-version"
source oracle/rust.sh >"$dir/harvest.log"
cat "$dir/harvest.log"
src="$dir/music.lsrk"
cat types.lsrk tick.lsrk exm1.lsrk stream.lsrk schedule.lsrk track.lsrk layers.lsrk session.lsrk vendor/math/types.lsrk vendor/math/turn.lsrk clock_tests.lsrk >"$src"
cp "$src" "$dir/replay.lsrk"
python3 oracle/replay.py "$dir/vectors" >>"$dir/replay.lsrk"
cat owned.lsrk >>"$dir/replay.lsrk"
cp "$dir/replay.lsrk" "$dir/portable.lsrk"
cat music_tests.lsrk owned.lsrk >>"$src"
if [[ ${1:-} != bench ]]; then
  "$LASER" test "$dir/replay.lsrk" --target=native64 2>&1 | tee "$dir/replay.log"
  python3 oracle/mutate.py "$dir" "$dir/replay.lsrk" | tee "$dir/mutations.log"
fi
"$LASER" verify "$src" --lean --target=native64 --json >"$dir/verification.json"
"$LASER" build "$src" --lean --release --target=native64 --emit-abi "$dir/abi" --static-lib "$dir/libmusic.a" --json >"$dir/native.json"
driver=main
if [[ ${1:-} == bench ]]; then driver=bench; fi
(cd "$RUST_TREE/game"; rustc --edition 2021 -O -C overflow-checks=yes "${deps[@]}" "$here/oracle/$driver.rs" -L "native=$dir" -l static=music -o "$dir/$driver")
if [[ $driver == bench ]]; then
  if [[ $(uname -s) == Darwin ]]; then command time -l "$dir/bench"
  else command time -v "$dir/bench"; fi
  exit
fi
"$dir/main" | tee "$dir/oracle.log"
"$LASER" build "$dir/portable.lsrk" --lean --release --target=wasm32 --wasm-ld-arg=-zstack-size=8388608 -o "$dir/music.wasm" --json >"$dir/wasm.json"
node oracle/wasm.mjs "$dir/music.wasm" | tee "$dir/wasm.log"
bash -eu -o pipefail oracle/generated.sh
bash -eu -o pipefail oracle/turn.sh music
bash -eu -o pipefail oracle/integrate.sh 2>&1 | tee "$dir/integration.log"
python3 oracle/audit.py "$dir" music replay portable
cat types.lsrk tick.lsrk exm1.lsrk stream.lsrk schedule.lsrk track.lsrk layers.lsrk session.lsrk vendor/math/types.lsrk vendor/math/turn.lsrk owned.lsrk oracle/boundaries.lsrk >"$dir/boundaries.lsrk"
"$LASER" test "$dir/boundaries.lsrk" --target=native64 2>&1 | tee "$dir/boundaries.log"
python3 oracle/audit.py "$dir" boundaries
python3 oracle/audit_mutations.py "$dir" | tee "$dir/audit-mutants.log"
python3 oracle/sweep_record.py
python3 oracle/evidence.py "$dir"
