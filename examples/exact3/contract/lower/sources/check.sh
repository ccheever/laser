#!/usr/bin/env bash
set -euo pipefail
export CARGO_PROFILE_RELEASE_LTO=false
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
if [[ ${1:-} != k ]]; then
    : "${RUST_TREE:?point RUST_TREE to the pinned Rust checkout}"
fi
group=$(cd "$(dirname "$0")" && pwd -P)
python3 -B "$group/oracle/check.py" "$@"
# The aggregate check stages its inputs under the target directory and
# removes the old report. Create that output exclusively in the stage.
if [[ $# == 0 && ! -e "$group/evidence.json" ]]; then
    target=$(cd "$CARGO_TARGET_DIR" && pwd -P)
    if [[ $group == "$target"/* ]]; then
        (set -C; cat "$target/sources-check/evidence.json" > "$group/evidence.json")
    fi
fi
