#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${PW_WORK:?run check.sh audit}"
for f in "$@"; do
    kmutate "$f" --root . --out "$PW_WORK/$f.tsv" --run 'if [ -n "${PW_SHELL_ENV:-}" ]; then . "$PW_SHELL_ENV"; fi; python3 -B oracle/mutate.py' || status=1
done
exit ${status:-0}
