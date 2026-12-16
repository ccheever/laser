#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
root=$PWD
export P2_SNAPSHOTS="${P2_SNAPSHOTS:-$(cd ../../../base/snapshot && pwd)}"
out="${P2_SCRATCH:-${CARGO_TARGET_DIR:?}/planar}/samples"
mkdir -p "$out"
out=$(cd "$out" && pwd)
export TMPDIR="$out" P2_SCRATCH="$out/work"
# Every mutant gets its own implementation files. Only read-only shared
# inputs are linked, so kmutate need not copy the entire game snapshot.
src=$(mktemp -d "$out/sources.XXXXXXXX")
trap 'rm -rf "$src"' EXIT
cp -R check.sh *.lsrk body ccd solver "$src/"
ln -s "$root/oracle" "$root/vendor" "$src/"
cd "$src"
for file in solver/row.lsrk solver/window.lsrk solver/plan/*.lsrk *.lsrk body/*.lsrk ccd/*.lsrk solver/lanes.lsrk solver/pass.lsrk solver/sleep.lsrk solver/batch.lsrk; do
    if [[ "$file" = types.lsrk ]]; then continue; fi
    if [[ $# -ne 0 && " $* " != *" $file "* ]]; then continue; fi
    echo "$file"
    limit=4
    if [[ "$file" = solver/row.lsrk ]]; then limit=40; fi
    if [[ "$file" = solver/window.lsrk ]]; then limit=22; fi
    if [[ "$file" = solver/pass.lsrk || "$file" = solver/sleep.lsrk || "$file" = solver/batch.lsrk ]]; then limit=12; fi
    if [[ "$file" = solver/plan/arrange.lsrk ]]; then limit=16; fi
    trial="$out/${file//\//_}.tsv"
    kmutate "$file" --root . --run './check.sh audit' --seed 1 --max "$limit" --out "$trial.new" || [[ $? == 1 && -s "$trial.new" ]]
    mv "$trial.new" "$trial"
    printf '%s\n' "${K_PIN:?}" > "$trial.pin"
done
