#!/usr/bin/env bash
set -eu
export CAM_REFERENCE="$1"
shift
mkdir -p "$CAM_REFERENCE/mutations"
result=0
# Every condition and arithmetic fault of each file, and 40 of its
# constants chosen with seed 1. A survivor makes kmutate exit 1; only a
# complete report can establish whether it is a documented equivalent.
review=0
sources=(*.lsrk)
if [[ "$#" -eq "${#sources[@]}" ]]; then review=1; fi
for path in "$@"; do
    report="$CAM_REFERENCE/mutations/$path.tsv"
    : > "$report"
    n=$(python3 oracle/sweep.py "$path")
    [[ "$n" -gt 0 ]] || continue
    kmutate "$path" --max "$n" --seed 1 --jobs "${CAM_JOBS:-3}" --root . --out "$report" \
      --run 'bash oracle/mutant.sh' || {
        [[ $? -eq 1 && -s "$report" ]] || exit 1
        result=1
    }
done
if [[ "$review" == 1 ]]; then
    python3 oracle/audit.py "$CAM_REFERENCE/mutations"
else
    exit "$result"
fi
