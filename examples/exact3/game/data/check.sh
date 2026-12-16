#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_RELEASE_LTO=false
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd)"
export LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd)"
export S="$(mktemp -d "$CARGO_TARGET_DIR/game_data.XXXXXX")"
export TMPDIR="$S"
echo "$S"
python3 ../../base/refresh.py vendor/base | tee "$S/base.log"
python3 - <<'PY'
import csv, os, sys
missing = [p for r in csv.DictReader(open('coverage.csv')) for p in r['k_paths'].split() if not os.path.exists(p)]
if missing: sys.exit(f'coverage.csv names K paths that do not exist: {missing}')
PY
python3 oracle/base.py > "$S/gd.lsrk"
cat $(cat modules) >> "$S/gd.lsrk"
python3 oracle/audit.py "$S/gd.lsrk"
if [[ ${1:-} == build ]]; then
    "$LASER" build "$S/gd.lsrk" --release --lean --target=native64 --emit-abi "$S/abi"
    "$LASER" build "$S/gd.lsrk" --release --lean --target=wasm32 --wasm-ld-arg -z --wasm-ld-arg stack-size=1048576 -o "$S/gd.wasm"
    exit
fi
: "${RUST_TREE:?Set RUST_TREE to the Exact3 checkout}" "${K_PIN:?}" "${EXACT3_PIN:?}"
printf '%s\n' "$K_PIN" > "$S/compiler-pin"
printf '%s\n' "$EXACT3_PIN" > "$S/exact3-pin"
rustc --version | tee "$S/rust-version"
export RUST_TREE="$(cd "$RUST_TREE" && pwd)"
if [[ ${1:-} == bench ]]; then
    (source oracle/bench.sh)
    exit
fi
trap 'python3 oracle/evidence.py "$?"' EXIT
rustc --edition=2021 -O oracle/unicode.rs -o "$S/unicode"
"$S/unicode" > "$S/escape.lsrk"
cmp escape.lsrk "$S/escape.lsrk"
(cd "$RUST_TREE/game"; cargo test -p exact-game-data --offline --locked) > "$S/stock.log"
(source oracle/vectors.sh)
python3 oracle/golden.py "$S/vectors.txt"
python3 oracle/replay.py
cat "$S/gd.lsrk" tests/*.lsrk > "$S/private.lsrk"
cat "$S/private.lsrk" "$S/replay.lsrk" > "$S/suite.lsrk"
python3 oracle/audit.py "$S/suite.lsrk"
"$LASER" test "$S/suite.lsrk" --target=native64 | tee "$S/test.log"
./shared/check.sh
(source oracle/check.sh)
(source oracle/adapter/run.sh)
python3 oracle/mutate.py > "$S/mutants.log"
grep -c '^refused' "$S/mutants.log"
printf 'Evidence written to %s/evidence.json\n' "$S"
