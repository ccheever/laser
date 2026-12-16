#!/usr/bin/env bash
set -euo pipefail
export group=$(cd "$(dirname "$0")" && pwd)
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd)
export LASER_CACHE_DIR=$(cd "$LASER_CACHE_DIR" && pwd)
export CARGO_PROFILE_RELEASE_LTO=false RUST_TEST_THREADS=2 TMPDIR="$CARGO_TARGET_DIR"
export here=$(mktemp -d "$TMPDIR/normalize.XXXXXXXX")
echo "$here"
if [[ ${1:-} != build ]]; then
  : "${RUST_TREE:?}"
  export RUST_TREE=$(cd "$RUST_TREE" && pwd)
fi
cd "$here"
python3 "$group/../oracle/join.py" . lex tree members walk normalize
"$LASER" verify graph.lsrk --lean > verify.log
grep "LEAN CHECKED" verify.log
if [[ ${1:-} == build ]]; then exit; fi
"$LASER" build graph.lsrk --release --lean --emit-abi "$here/abi" --static-lib "$here/libnorm.a" >native.log
rustc --edition 2024 --crate-name norm_ffi --crate-type rlib abi/graph.rs -O -L "$here" -l static=norm -o libnorm_ffi.rlib
source "$group/oracle/stock.sh"
