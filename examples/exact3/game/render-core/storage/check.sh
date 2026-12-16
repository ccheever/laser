#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-rust}}"
export CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1
mkdir -p "$LASER_CACHE_DIR" "$CARGO_TARGET_DIR"
export TMPDIR="$(mktemp -d "$CARGO_TARGET_DIR/rcstorage.XXXXXXXX")"
export PATH="$HOME/.bun-1.4.5/bin:$PATH"
# Honor an explicit driver or a configured system ICD. On headless Linux
# use an existing Playwright SwiftShader installation for real readbacks.
if [[ $(uname -s) == Linux && -z "${VK_DRIVER_FILES:-}${VK_ICD_FILENAMES:-}" && ! -d /usr/share/vulkan/icd.d ]]; then
    for manifest in "${XDG_CACHE_HOME:-$HOME/.cache}"/ms-playwright/chromium*/*/vk_swiftshader_icd.json; do
        if [[ -f "$manifest" ]]; then export VK_DRIVER_FILES="$manifest"; fi
    done
fi
python3 oracle/run.py "$TMPDIR" "${1:-check}"
if [[ ${1:-check} == check && -z "${RC_JOIN_CHECK:-}" ]]; then
    python3 oracle/ledger.py
fi
