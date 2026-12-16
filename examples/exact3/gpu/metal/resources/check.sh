#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
export PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true
# One thread places the test label on the allocation fixture’s output line.
export RUST_TEST_THREADS=2
export TMPDIR="$CARGO_TARGET_DIR/metal_resources"
mkdir -p "$TMPDIR"
if [[ $(uname -s) == Darwin && -z ${SDKROOT:-} ]]; then
    pkg=com.apple.pkg.CLTools_macOS_SDK
    volume=$(pkgutil --pkg-info "$pkg" | awk '/^volume: / {print $2}')
    sdkdir=$(pkgutil --files "$pkg" | awk '/CommandLineTools\/SDKs$/ {print}')
    for sdk in "$volume$sdkdir"/MacOSX26.*.sdk; do
        if [[ -d $sdk ]]; then export SDKROOT="$sdk"; fi
    done
fi
case ${1:-check} in
    sweep) source oracle/sweep.sh; exit ;;
    sweep-flight|sweep-tables|sweep-effects)
        name=${1#sweep-}
        python3 oracle/seams.py "$name" stage
        cd "$TMPDIR/$name"
        kmutate "gm_resource_$name.lsrk" --root . --run '"$LASER" test '"$name"'.lsrk --json' --out "$TMPDIR/$name-mutations.tsv"
        exit ;;
    build)
        python3 ../oracle/group.py build
        for name in tables flight effects; do
            python3 oracle/seams.py "$name" stage
            "$LASER" build "$TMPDIR/$name/gm_resource_$name.lsrk" --release --lean --emit-abi "$TMPDIR/$name/abi" --static-lib "$TMPDIR/$name/libseam.a"
        done
        "$LASER" build "$TMPDIR/gm_resource_plan.lsrk" --release --lean --emit-abi "$TMPDIR/abi" --static-lib "$TMPDIR/libplan.a"
        exit ;;
    replay)
        python3 ../oracle/group.py replay
        for name in tables flight effects; do
            python3 oracle/seams.py "$name" stage
            "$LASER" test "$TMPDIR/$name/$name.lsrk" --json
        done
        python3 -c 'from oracle.plan import stage; from pathlib import Path; import os; stage(Path(os.environ["TMPDIR"])/"plan")'
        "$LASER" test "$TMPDIR/plan/plan.lsrk" --json
        exit ;;
    frames) exec python3 oracle/frames.py "${2:-check}" ;;
    controls|wasm) exec python3 oracle/integrate.py "$1" ;;
    bench)
        python3 ../oracle/group.py build
        python3 oracle/bench.py
        exit ;;
    check|record)
        if [[ $(uname -s) == Darwin ]]; then python3 oracle/frames.py "${1:-check}"; fi ;;
esac
python3 ../oracle/group.py "$@"
if [[ ${1:-check} == check || ${1:-check} == record ]]; then
    python3 oracle/integrate.py
fi
