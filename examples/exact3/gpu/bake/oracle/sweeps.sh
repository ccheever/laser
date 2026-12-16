#!/usr/bin/env bash
# Select only the implementation files that changed. One sweep at a time.
set -euo pipefail
cd "$(dirname "$0")/.."
out="${CARGO_TARGET_DIR:?}/gpu-bake/sweeps"
mkdir -p "$out"
export TMPDIR="$out"
if (( !$# )); then echo "usage: bash oracle/sweeps.sh FILE.lsrk ..." >&2; exit 2; fi
for file in "$@"; do
    name=${file##*/}
    name=${name%.lsrk}
    unset GB_TAGS
    run='bash oracle/mutate.sh'
    fast=
    case "$file" in
        coordinate_one.lsrk|owned/streaming.lsrk)
            fast="python3 oracle/coordinate_stage.py $name"
            run="python3 oracle/coordinate_stage.py both" ;;
        owned/fields.lsrk|types.lsrk) echo "declaration only" >&2; exit 2 ;;
        owned/*.lsrk) fast="bash oracle/owned-mutate.sh $name" ;;
        compiler.lsrk) export GB_TAGS=command ;;
        rewrite.lsrk) export GB_TAGS=compact ;;
        game.lsrk) export GB_TAGS=game ;;
        reflect.lsrk) export GB_TAGS=key,binding ;;
        metal.lsrk) export GB_TAGS=slots ;;
        dxil.lsrk) export GB_TAGS=sampler ;;
        vulkan.lsrk) export GB_TAGS=probe,pipe ;;
        route.lsrk) export GB_TAGS=route,abi ;;
        sampling.lsrk) fast='bash oracle/sample-mutation.sh' ;;
        variants.lsrk) export GB_TAGS=layout,variants ;;
        output.lsrk) fast='bash oracle/output-mutation.sh' ;;
        entries.lsrk) export GB_TAGS=hold,override ;;
        *) echo "unknown source $file" >&2; exit 2 ;;
    esac
    if [[ -z $fast ]]; then
        fast="GB_TAGS=$GB_TAGS bash oracle/mutate.sh"
        unset GB_TAGS
    fi
    report="$out/$name.tsv"
    rm -f "$report"
    kmutate "$file" --root . --fast "$fast" --run "$run" --max 40 --jobs 2 --out "$report" || test -s "$report"
done
