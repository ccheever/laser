#!/usr/bin/env bash
# kmutate runs this in the private copy corresponding to a single fault.
set -euo pipefail
export d="$(mktemp -d "${TMPDIR:-$CARGO_TARGET_DIR}/num-trial.XXXXXXXX")"
trap 'rm -rf "$d"' EXIT
bash oracle/join.sh
if [[ ${1:-} == text ]]; then
    python3 oracle/text_fast.py
else
    cat "$d/direct.lsrk" oracle/vectors.lsrk > "$d/trial.lsrk"
fi
"$LASER" test "$d/trial.lsrk" --target=native64 --json > "$d/report.json"
python3 oracle/results.py "$d/trial.lsrk" "$d/report.json"
