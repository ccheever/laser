#!/usr/bin/env bash
# Native comparison of the grid alone against the pinned Rust build.
set -eu
src=$PWD
compiler=$(cd "$RUST_TREE" && rustup which rustc)
deps=()
while IFS=$'\t' read -r key value; do
    case "$key" in
        path) deps+=(-L "dependency=$value");;
        exact_scene) scene="$value";;
    esac
done <"$CARGO_TARGET_DIR/scene-check/artifacts-compare.tsv"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export TMPDIR="$work"
cat types.lsrk pixel_grid.lsrk >"$work/scene.lsrk"
cd "$work"
"$LASER" build scene.lsrk --release --lean --target=native64 --emit-abi abi --static-lib "$work/libscene.a" >/dev/null
sed '/mod reorder;/,$d' "$src/oracle/main.rs" >compare.rs
cp "$src/oracle/grid.rs" .
echo 'mod grid; fn main(){grid::run()}' >>compare.rs
"$compiler" --edition 2021 -C panic=abort -C opt-level=3 "${deps[@]}" --extern exact_scene="$scene" compare.rs -L . -l static=scene -o compare
ulimit -c 0
./compare
