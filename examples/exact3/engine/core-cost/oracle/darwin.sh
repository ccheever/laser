#!/usr/bin/env bash
set -eu
args=()
for arg in "$@"; do
    if [[ "$arg" != -fuse-ld=lld ]]; then args+=("$arg"); fi
done
exec "$CC_REAL_CLANG" "${args[@]}"
