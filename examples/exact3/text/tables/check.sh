#!/bin/bash
set -euo pipefail
: "$LASER" "$LASER_LEAN_CHECK" "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd)"
export LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd)"
if [[ -n "${EXACT_UCD_DIR:-}" ]]; then
    official=$(cd "$EXACT_UCD_DIR" && pwd)
    export EXACT_UCD_DIR="$official"
fi
if [[ "${1:-}" != library && -n "${RUST_TREE:-}" ]]; then
    tree=$(cd "$RUST_TREE" && pwd)
    export RUST_TREE="$tree"
fi
cd "$(dirname "$0")"
export TT_ROOT="$PWD"
work=$(mktemp -d "$CARGO_TARGET_DIR/text-tables.XXXXXXXX")
export TMPDIR="$work" CLANG_MODULE_CACHE_PATH="$work/clang" RUST_TEST_THREADS=4
echo "Artifacts in $TMPDIR"
if [[ "$#" == 1 && "$1" == library ]]; then
    exec bash oracle/library.sh
fi
: "$RUST_TREE"
if [[ "$#" == 1 && "$1" == bench ]]; then
    bash oracle/reference.sh
    bash oracle/library.sh
    exec bash oracle/bench.sh
fi
if [[ "$#" != 0 ]]; then echo 'usage: check.sh [library|bench]' >&2; exit 2; fi
# A standalone checkout can provide the compiler revision or use the
# executable digest. The coordinated build also publishes its pin.
if [[ -z "${COMPILER_PIN:-}" && -n "${KPORT:-}" && -f "$KPORT/compiler-pin" ]]; then
    COMPILER_PIN=$(cat "$KPORT/compiler-pin")
    export COMPILER_PIN
fi
echo '{"ok":false,"reason":"check not completed"}' > evidence.json
bash oracle/run.sh 2>&1 | tee "$TMPDIR/differential.log"
bash oracle/adapter/run.sh 2>&1 | tee "$TMPDIR/integration.log"
python3 oracle/evidence.py
