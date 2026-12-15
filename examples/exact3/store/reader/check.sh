#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export S="$CARGO_TARGET_DIR/store-reader"
mkdir -p "$S"
export CARGO_TARGET_DIR="$S/reference-target"
export TMPDIR="$S" PYTHONDONTWRITEBYTECODE=1
export CARGO_PROFILE_RELEASE_LTO=false
gcc_ld="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld"
if [[ -d "$gcc_ld" ]]; then export PATH="$gcc_ld:$PATH"; fi
if [[ ${1:-} == build ]]; then exec bash oracle/full.sh; fi
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?}}"
if [[ ${1:-} == bench ]]; then exec bash oracle/bench.sh; fi
python3 oracle/evidence.py start
run() { python3 oracle/evidence.py "$@"; }
run 0 python3 ../../base/refresh.py vendor/base/006
run 0 bash oracle/harvest.sh
run 1 bash oracle/build.sh
run 1 bash oracle/full.sh
run 1 bash oracle/base_case.sh
run 0 python3 oracle/parts.py harvest
run 2 "$LASER" test "$S/partv.lsrk"
run 2 python3 oracle/mutate.py "$S/partv.lsrk" oracle/parts.tsv
run 0 python3 oracle/chain.py harvest
run 2 "$LASER" test "$S/chain.lsrk"
run 0 python3 oracle/images.py harvest
run 2 "$LASER" test "$S/images.lsrk"
run 0 python3 oracle/subset.py
run 2 "$LASER" test "$S/subset.lsrk"
run 2 python3 oracle/mutate.py "$S/subset.lsrk" oracle/native.tsv
# Generated inputs, Rust beside K in one process (findings 1, 2, 4, 8; R11),
# their kept cases through the three K builds, and the committed vectors with
# the seeded faults they must refuse, with no Rust tree in the replay.
run 3 bash oracle/generated.sh
# Native, sanitized and Pilot builds of the first 300 kept cases; regression.py replays all.
run 0 python3 oracle/images.py generated generated 300
run 2 "$LASER" test "$S/generated.lsrk"
run 2 python3 oracle/regression.py
run 2 python3 oracle/mutants.py oracle/audit-mutations.tsv
run 1 bash oracle/selector.sh
run 1 bash oracle/wasm.sh "$S/selector.lsrk" selector
if [[ ${1:-} == --compact ]]; then
    run 0 python3 oracle/vectors.py
else
    run 2 python3 oracle/vectors.py --bulk
fi
run 2 "$LASER" test "$S/replay.lsrk"
run 2 python3 oracle/mutate.py "$S/replay.lsrk" oracle/mutations.tsv
run 1 rustc -O --edition=2021 oracle/native.rs -L "$S" -l static=rd -o "$S/replay"
run 1 "$S/replay" "$S/harvest/reader.bin"
run 3 bash oracle/adapter/run.sh
# The native writer's own tests as the dependent that reaches the native reader (finding 4).
run 3 bash oracle/adapter/host.sh
# R9: each route answered wrongly by K must fail the integrated tests.
run 3 bash oracle/adapter/r9.sh
bash oracle/seedcheck.sh
run 3 bash oracle/adapter/hourly.sh
run 1 bash oracle/hourly.sh
python3 oracle/evidence.py finish
