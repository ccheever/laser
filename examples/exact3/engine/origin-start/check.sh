#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export S="$CARGO_TARGET_DIR/ost"
mkdir -p "$S" "$LASER_CACHE_DIR"
export TMPDIR="$S" PYTHONDONTWRITEBYTECODE=1
if [[ -n ${RUST_TREE:-} ]]; then export RUST_TREE=$(cd "$RUST_TREE" && pwd); fi
for sdk in /Library/Developer/CommandLineTools/SDKs/MacOSX26.sdk; do
    if [[ -d $sdk ]]; then export SDKROOT=$sdk; fi
done
cd "$(dirname "$0")"
exec python3 oracle/run.py "$@"
