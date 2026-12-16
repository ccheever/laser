#!/usr/bin/env bash
set -euo pipefail
export AT_WORK="${ACCESS_WORK:-${CARGO_TARGET_DIR:?}/at_access}"
mkdir -p "$AT_WORK"
AT_WORK=$(cd "$AT_WORK" && pwd -P)
case "${1:-full}" in
    build|replay|faults|mutations) ;;
    *)
        RUST_TREE=$(cd "${RUST_TREE:?set RUST_TREE to the pinned checkout}" && pwd -P)
        export RUST_TREE
        ;;
esac
export CARGO_TARGET_DIR="$AT_WORK/cargo" TMPDIR="$AT_WORK" CARGO_NET_OFFLINE=true
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=false
cd "$(dirname "$0")"
case "${1:-}" in
    graph) exec python3 -B -u oracle/all_groups.py ;;
    faults) exec python3 -B -u oracle/owner_faults.py ;;
    *) exec python3 -B -u oracle/check.py "$@" ;;
esac
