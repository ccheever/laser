#!/usr/bin/env bash
set -euo pipefail
: "${KMUTATE_ROOT:?}" "${SPLIT_SOURCE:?}" "${SPLIT_PASSES:?}"
export CARGO_TARGET_DIR="$KMUTATE_ROOT/check-output"
./check.sh "$1"
if [[ "$1" == replay ]]; then
    digest=$(shasum -a 256 "$SPLIT_SOURCE")
    cp "$SPLIT_SOURCE" "$SPLIT_PASSES.${digest%% *}"
    printf '%s\n' "$digest" >> "$SPLIT_PASSES"
fi
