#!/usr/bin/env bash
set -eu
src=$PWD
compiler=$(cd "$RUST_TREE" && rustup which rustc)
deps=()
while IFS=$'\t' read -r key value; do
    case "$key" in
        path) deps+=(-L "dependency=$value");;
        exact_scene) scene="$value";;
        exact_scene_images) images="$value";;
    esac
done <"$CARGO_TARGET_DIR/scene-check/artifacts-compare.tsv"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export TMPDIR="$work" SCENE_DIR="$src"
cat types.lsrk vendor/base/text.lsrk reorder_payload.lsrk walk_stub.lsrk symbol.lsrk vendor/base/codec.lsrk bytes.lsrk shadow.lsrk >"$work/scene.lsrk"
cd "$work"
"$LASER" build scene.lsrk --release --lean --target=native64 --emit-abi abi --static-lib "$work/libscene.a" >/dev/null
sed '/mod reorder;/,$d' "$src/oracle/main.rs" >compare.rs
sed 's/1_000_000/10000/g;s/0x10ffff/0x2fff/g' "$src/oracle/catalogue.rs" >catalogue.rs
echo 'mod catalogue; fn main(){catalogue::run()}' >>compare.rs
"$compiler" --edition 2021 -C panic=abort -C opt-level=3 "${deps[@]}" --extern exact_scene="$scene" --extern exact_scene_images="$images" compare.rs -L . -l static=scene -o compare
ulimit -c 0
./compare
bash "$src/oracle/profiles.sh" "$compiler"
