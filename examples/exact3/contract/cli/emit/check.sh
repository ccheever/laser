#!/usr/bin/env bash
set -eu
if [[ -n ${EMIT_SHELL_INIT:-} ]]; then source "$EMIT_SHELL_INIT"; fi
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_TEST_DEBUG=0
exec python3 -u oracle/check.py "$@"
