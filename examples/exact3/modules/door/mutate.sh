#!/bin/bash
set -eu
cd "$(dirname "$0")"
export TMPDIR="$(dirname "$CARGO_TARGET_DIR")/door-mutations"
mkdir -p "$TMPDIR"
if [ "$#" -eq 0 ]; then
    set -- *.lsrk
fi
status=0
for file in "$@"; do
    name=${file%.lsrk}
    case "$name" in
        ''|*[!a-z_]*) echo "Expected a local implementation file" >&2; exit 2 ;;
    esac
    cmd="python3 -B oracle/mutate.py $name"
    if [ -n "${LANE_ROOT:-}" ] && [ -f "$LANE_ROOT/lane-env.sh" ]; then
        cmd='. "$LANE_ROOT/lane-env.sh" && '"$cmd"
    fi
    kmutate "$name.lsrk" --root . --run "$cmd" --timeout 80 --jobs 1 \
        --out "$TMPDIR/$name.tsv" || status=1
done
exit "$status"
