#!/usr/bin/env bash
set -euo pipefail
view=$(cd "$(dirname "$BASH_SOURCE")/.." && pwd)
if [[ -f frames.lsrk && -f joined.lsrk ]]; then
    source "$view/oracle/seeded.sh"
fi
cd "$view"
export VIEW_WORK="${VIEW_WORK:-$CARGO_TARGET_DIR/contract-syntax-view/mutations}"
mkdir -p "$VIEW_WORK"
export TMPDIR="$VIEW_WORK"
python3 oracle/stage.py
python3 ../oracle/join.py "$VIEW_WORK" lex tree members cursor
mv "$VIEW_WORK/joined.lsrk" "$VIEW_WORK/prefix.lsrk"
cp oracle/extents.txt "$VIEW_WORK"
(cd "$VIEW_WORK" && python3 "$view/oracle/replay.py" > replay.lsrk)
python3 -B oracle/audit.py
python3 -B oracle/survivors.py | tee "$VIEW_WORK/survivors.log"

# Test two files at a time. Every command uses its own kmutate copy.
view_mutation() {
    export VIEW_FILE="$1"
    shift
    cp "$VIEW_FILE" "$VIEW_WORK"
    local run='python3 -B oracle/trial.py'
    kmutate "$VIEW_FILE" --root . --run "$run" --max 1 --seed 1139 --out "$VIEW_WORK/$VIEW_FILE.tsv" "$@"
}
result=0
first=
for file in ${VIEW_FILES:-$(cat sources.txt)}; do
    if [[ -z "$first" ]]; then
        view_mutation "$file" "$@" &
        first=$!
    else
        view_mutation "$file" "$@" || result=1
        wait "$first" || result=1
        first=
    fi
done
if [[ -n "$first" ]]; then wait "$first" || result=1; fi
exit "$result"
