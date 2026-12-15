#!/bin/bash
# kmutate runs this command in a private copy of the entire crate.
set -euo pipefail
cd "$(dirname "$0")/.."
tmp=$(mktemp -d "${TMPDIR:?}/ct-mutation.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
{
    cat certify.lsrk tables.lsrk cmap.lsrk
    sed -n '/^fn ct_compare_map(/,/^fn ct_class_mask(/{ /^fn ct_class_mask(/!p; }' oracle/replay.lsrk
    python3 oracle/embed.py oracle/utf.bin.gz | sed -n '/^pub fn test_ct_tables()/,/^pub fn test_ct_scalars()/{ /^pub fn test_ct_scalars()/!p; }'
    if test -e oracle/face_cases.lsrk; then cat oracle/face_cases.lsrk; fi
} | sed '/^pub fn test_/i\
@export_abi
' >"$tmp/face.lsrk"
"$LASER" build "$tmp/face.lsrk" --target=wasm32 --release --lean --wasm-ld-arg -zstack-size=1048576 -o "$tmp/face.wasm"
node oracle/wasm.js "$tmp/face.wasm"
