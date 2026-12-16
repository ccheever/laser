#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_RELEASE_LTO=false
if [[ "${1:-check}" == check && "${RC_JOIN_CHECK:-}" != 1 ]]; then
    export PATH="$HOME/.bun-1.4.5/bin:$PATH"
    if ! command -v bun >/dev/null || [[ "$(bun --version)" != 1.4.5 ]]; then
        echo "render-core registration tests require Bun 1.4.5 on PATH or under ~/.bun-1.4.5/bin" >&2
        exit 1
    fi
fi
exec python3 -B oracle/audit.py "$@"
