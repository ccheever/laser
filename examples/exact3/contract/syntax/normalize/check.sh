#!/usr/bin/env bash
set -euo pipefail
group=$(cd "$(dirname "$0")" && pwd -P)
export group
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd)
export LASER_CACHE_DIR=$(cd "$LASER_CACHE_DIR" && pwd)
export CARGO_PROFILE_RELEASE_LTO=false RUST_TEST_THREADS=2 TMPDIR="$CARGO_TARGET_DIR"
here=$(mktemp -d "$TMPDIR/normalize.XXXXXXXX")
export here
echo "$here"
if [[ ${1:-} != build ]]; then
  : "${RUST_TREE:?}"
  RUST_TREE=$(cd "$RUST_TREE" && pwd -P)
  export RUST_TREE
fi
cd "$here"
unset NORM_SKIP NORM_CHALLENGE KMUTATE_ROOT
export PYTHONNOUSERSITE=1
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
# Replay and mutation use disjoint destinations. At most two workers
# per suite. Both must finish successfully before accepting evidence.
python3 -B "$group/oracle/parity.py" &
parity_pid=$!
failed=0
bash "$group/oracle/mutate.sh" 2>&1 | tee mutation-run.log || failed=1
wait "$parity_pid" || failed=1
if [[ $failed != 0 ]]; then exit 1; fi
python3 -B "$group/oracle/guards.py"
python3 -B "$group/oracle/progress.py"
python3 -B "$group/oracle/audit.py"
cat "$group"/oracle/guards/*.lsrk "$group/oracle"/progress*.lsrk > guards.lsrk
PYTHONPATH="$group/oracle" python3 -B -c 'from parity import run,Path;run(Path("guards.lsrk"))'
./driver generate >generated.log 2>&1 &
generate_pid=$!
python3 -B "$group/oracle/reached.py" || failed=1
wait "$generate_pid" || failed=1
cat generated.log
if [[ $failed != 0 ]]; then exit 1; fi
source "$group/oracle/adapter/run.sh"
python3 -B "$group/oracle/evidence.py"
echo "Evidence written to $here/evidence.json"
cat evidence.json
