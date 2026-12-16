#!/usr/bin/env bash
set -eu
src=$PWD
compiler=$(cd "$RUST_TREE" && rustup which rustc)
deps=()
while IFS=$'\t' read -r key value; do
    case "$key" in
        path) deps+=(-L "dependency=$value");;
        serde_json) json="$value";;
    esac
done <"$CARGO_TARGET_DIR/scene-check/artifacts-vectors.tsv"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export TMPDIR="$work"
cp vector_build.lsrk "$work/scene.lsrk"
cd "$work"
python3 "$src/oracle/fixtures.py"
"$LASER" build scene.lsrk --release --lean --target=native64 --emit-abi abi --static-lib "$work/libscene.a" >/dev/null
flags=(--edition 2021 -C panic=abort -C opt-level=3 "${deps[@]}" --extern serde_json="$json")
ulimit -c 0
"$compiler" "${flags[@]}" --cfg compare_schema "$src/oracle/select.rs" -L . -l static=scene -o compare
./compare 10000
if [ "$#" = 1 ]; then
    "$compiler" "${flags[@]}" "$src/oracle/select.rs" -o select
    ./select
    cmp features.bin "$src/oracle/vectors/features.bin"
    cp catalogue.bin "$1"
fi
