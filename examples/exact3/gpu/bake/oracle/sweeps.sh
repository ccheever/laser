#!/usr/bin/env bash
# Re-run the longer seeded sweeps separately from the per-check faults.
set -euo pipefail
cd "$(dirname "$0")/.."
out="${CARGO_TARGET_DIR:?}/gpu-bake/sweeps"
mkdir -p "$out"
export TMPDIR="$out"
for module in coordinate_one compiler rewrite game reflect metal dxil vulkan route sampling variants output entries; do
    command='bash oracle/mutate.sh'
    case "$module" in
        coordinate_one) export GB_TAGS=coordinate ;;
        compiler) export GB_TAGS=command ;;
        rewrite) export GB_TAGS=compact ;;
        game) export GB_TAGS=game ;;
        reflect) export GB_TAGS=key,binding ;;
        metal) export GB_TAGS=slots ;;
        dxil) export GB_TAGS=sampler ;;
        vulkan) export GB_TAGS=probe,pipe ;;
        route) export GB_TAGS=route,abi ;;
        sampling) command='bash oracle/sample-mutation.sh' ;;
        variants) export GB_TAGS=layout,variants ;;
        output) command='bash oracle/output-mutation.sh' ;;
        entries) export GB_TAGS=hold,override ;;
    esac
    report="$out/$module.tsv"
    rm -f "$report"
    kmutate "$module.lsrk" --root . --run "$command" --out "$report" || test -s "$report"
done
for file in owned/*.lsrk; do
    [[ $file == owned/fields.lsrk ]] && continue
    name=${file##*/}
    name=${name%.lsrk}
    report="$out/$name.tsv"
    rm -f "$report"
    kmutate "$file" --root . --run "bash oracle/owned-mutate.sh $name" --out "$report" || test -s "$report"
done
python3 oracle/sweep_counts.py "$out"
