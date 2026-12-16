#!/usr/bin/env bash
# Focused native comparison for surviving faults. Use Cargo's recorded
# dependency paths, exactly as the production comparison does.
set -eu
src=$PWD
compiler=$(cd "$RUST_TREE" && rustup which rustc)
artifacts="$CARGO_TARGET_DIR/scene-check/artifacts-vectors.tsv"
deps=()
while IFS=$'\t' read -r key value; do
    case "$key" in
        path) deps+=(-L "dependency=$value");;
        exact_scene) scene="$value";;
    esac
done <"$artifacts"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export TMPDIR="$work"
python3 - <<'PYK' >"$work/scene.lsrk"
from pathlib import Path
for name in ("types","revision","layout_source","publication"):
    print(Path(name+".lsrk").read_text().split("fn scene_emit_name(")[0])
PYK
cd "$work"
python3 "$src/oracle/fixtures.py"
"$LASER" build scene.lsrk --release --lean --target=native64 --emit-abi abi --static-lib "$work/libscene.a" >/dev/null
"$compiler" --edition 2021 -C panic=abort -C opt-level=3 "${deps[@]}" --extern exact_scene="$scene" --cfg compare_publication "$src/oracle/publication.rs" -L . -l static=scene -o compare
./compare 10000
