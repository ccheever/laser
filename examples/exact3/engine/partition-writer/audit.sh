#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${PW_WORK:?run check.sh audit}"
export PW_LASER="$LASER" PW_LEAN="$LASER_LEAN_CHECK" PW_CACHE="$LASER_CACHE_DIR"
for f in "$@"; do
    kmutate "$f" --root . --out "$PW_WORK/$f.tsv" --run 'if [ -n "${PW_SHELL_ENV:-}" ]; then . "$PW_SHELL_ENV"; fi; export LASER="$PW_LASER" LASER_LEAN_CHECK="$PW_LEAN" LASER_CACHE_DIR="$PW_CACHE"; python3 -B oracle/mutate.py' || status=1
done
exit ${status:-0}
