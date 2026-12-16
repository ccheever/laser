#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export LASER="$(command -v "$LASER")" LASER_LEAN_CHECK="$(command -v "$LASER_LEAN_CHECK")"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd -P)" LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd -P)"
if [[ -n ${RUST_TREE:-} ]]; then
    export RUST_TREE="$(cd "$RUST_TREE" && pwd -P)"
    pin=$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["packageManager"].split("@")[1])' "$RUST_TREE/package.json")
    if [[ -x "$HOME/.bun-$pin/bin/bun" ]]; then export PATH="$HOME/.bun-$pin/bin:$PATH"; fi
fi
export CARGO_PROFILE_RELEASE_LTO=false PYTHONDONTWRITEBYTECODE=1
export TMPDIR="$(mktemp -d "$CARGO_TARGET_DIR/integration.XXXXXXXX")"
echo "Results in $TMPDIR"
python3 oracle/check.py "${1:-check}"
if [[ ${1:-check} == check ]]; then
    python3 oracle/adapter/release.py "$TMPDIR"
fi
