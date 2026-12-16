#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}"
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then CARGO_TARGET_DIR=$(mktemp -d); fi
mkdir -p "$CARGO_TARGET_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd -P)"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true CARGO_PROFILE_RELEASE_LTO=false
# One thread places the test label on the allocation fixture’s output line.
export RUST_TEST_THREADS=2
export TMPDIR="$CARGO_TARGET_DIR/metal_resources"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
if [[ $(uname -s) == Darwin && -z ${SDKROOT:-} ]]; then
    SDKROOT=$(xcrun --sdk macosx --show-sdk-path)
    export SDKROOT
fi
case ${1:-check} in
    replay|build|sweep-*|wasm) ;;
    *)
        : "${RUST_TREE:?Set RUST_TREE to the pinned Exact3 source directory}"
        export RUST_TREE="$(cd "$RUST_TREE" && pwd -P)" ;;
esac
case ${1:-check} in
    sweep-*) source oracle/sweep.sh; exit ;;
    build)
        python3 ../oracle/group.py build
        for name in tables flight effects registry; do
            python3 oracle/seams.py "$name" stage
            "$LASER" build "$TMPDIR/$name/gm_resource_$name.lsrk" --release --lean --emit-abi "$TMPDIR/$name/abi" --static-lib "$TMPDIR/$name/libseam.a"
        done
        "$LASER" build "$TMPDIR/gm_resource_plan.lsrk" --release --lean --emit-abi "$TMPDIR/abi" --static-lib "$TMPDIR/libplan.a"
        exit ;;
    replay)
        python3 ../oracle/group.py replay
        for name in tables flight effects registry; do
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
    check|record|harvest) exec python3 oracle/audit.py "$@" ;;
    *) echo "Unknown resources action: $1" >&2; exit 2 ;;
esac
