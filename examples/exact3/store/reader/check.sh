#!/usr/bin/env bash
source "${LANE_ROOT:-/home/ccheever/k-port/lanes/store-reader}/lane-env.sh"
set -euo pipefail
cd "$(dirname "$0")"
export S="$LANE_ROOT/scratch"
export TMPDIR="$S"
export PATH="$(rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin/gcc-ld:$PATH"
if [[ ${1:-} == bench ]]; then exec bash oracle/bench.sh; fi
python3 oracle/evidence.py start
run() { python3 oracle/evidence.py "$@"; }
run 0 bash oracle/harvest.sh
run 1 bash oracle/build.sh
run 1 bash oracle/full.sh
run 0 python3 oracle/parts.py harvest
run 2 "$LASER" test "$S/partv.lsrk"
run 2 python3 oracle/mutate.py "$S/partv.lsrk" oracle/parts.tsv
run 0 python3 oracle/chain.py harvest
run 2 "$LASER" test "$S/chain.lsrk"
run 1 bash oracle/selector.sh
run 1 bash oracle/wasm.sh "$S/selector.lsrk" selector
run 2 python3 oracle/vectors.py --bulk
run 2 "$LASER" test "$S/replay.lsrk"
run 2 python3 oracle/mutate.py "$S/replay.lsrk" oracle/mutations.tsv
run 1 rustc -O --edition=2021 oracle/native.rs -L "$S" -l static=rd -o "$S/replay"
run 1 "$S/replay" "$S/harvest/reader.bin"
run 3 bash oracle/adapter/run.sh
python3 oracle/evidence.py finish
