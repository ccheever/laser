#!/bin/bash
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -eu
cd "$(dirname "$0")/.."
out="${CARGO_TARGET_DIR:?}/../tiles/seeds"
mkdir -p "$out"
export TMPDIR="$out" PYTHONDONTWRITEBYTECODE=1
if [ "$#" = 0 ]; then set -- save.lsrk scopes.lsrk examples.lsrk query.lsrk lib.lsrk picture.lsrk text.lsrk payload.lsrk kept.lsrk types.lsrk; fi
export GT_REFERENCE="$out/reference-$$.lsrk"
python3 -c 'import sys; sys.path.insert(0,"oracle"); import seed; from pathlib import Path; print(seed.source()+"\n"+Path("oracle/replay.lsrk").read_text()+"\n"+Path("oracle/vectors.lsrk").read_text(),end="")' >"$GT_REFERENCE"
result=0
for f in "$@"; do
    rm -f "$out/$f.tsv"
    kmutate "$f" --jobs 2 --timeout 45 --root . --run 'if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 oracle/seed.py' --out "$out/$f.tsv" || result=1
done
exit "$result"
