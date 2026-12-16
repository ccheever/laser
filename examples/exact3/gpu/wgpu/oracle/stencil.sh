#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
dest="${CARGO_TARGET_DIR:?}/wgpu-stencil"
mkdir -p "$dest"
export TMPDIR="$dest"
{
    for f in vendor/base/007/{checksum,radix} schema types lifecycle pacing shader wire table commands bindings compute render errors validate recorder view; do
        cat "vendor/device/$f.lsrk"
        printf '\n'
    done
    cat repro/device/stencil.lsrk
} > "$dest/stencil.lsrk"
exec "$LASER" test "$dest/stencil.lsrk"
