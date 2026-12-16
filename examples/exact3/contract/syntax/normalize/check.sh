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
source "$group/oracle/build.sh"
if [[ ${1:-} == build ]]; then exit 0; fi
source "$group/oracle/stock.sh"
if [[ ${1:-} == bench ]]; then exit 0; fi
python3 -B "$group/oracle/replay.py"
cmp hashes.txt "$group/oracle/hashes.txt"
python3 -B - <<'VERIFY'
from pathlib import Path
import lzma,os
with lzma.open(Path(os.environ["group"])/"oracle/vectors.xz") as vectors, open("loans.bin","rb") as loans:
    while True:
        data=loans.read(65536)
        assert vectors.read(65536)==data
        if not data:break
VERIFY
python3 -B "$group/oracle/limits.py"
node "$group/oracle/wasm.js" | tee wasm-run.log
if [[ $(ulimit -s) != unlimited && $(ulimit -s) -lt 32768 ]]; then ulimit -s 32768; fi
python3 -B "$group/oracle/parity.py"
(bash "$group/oracle/mutate.sh") |& tee mutation-run.log
python3 -B "$group/oracle/audit.py"
python3 -B "$group/oracle/boundaries.py"
source "$group/oracle/adapter/run.sh"
python3 -B "$group/oracle/evidence.py"
cp evidence.json "$group/evidence.json"
cat evidence.json
