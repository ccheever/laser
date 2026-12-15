#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} && -f $LANE_ROOT/lane-env.sh ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
set -euo pipefail
cd "$(dirname "$0")/.."
source oracle/env.sh
run=${CE_MUTATION_RUN:-mutations}
[[ $run =~ ^[a-zA-Z0-9][a-zA-Z0-9_-]*$ ]] || { echo "Invalid CE_MUTATION_RUN" >&2; exit 2; }
export TMPDIR="$CARGO_TARGET_DIR/core-engine/$run"
mkdir -p "$TMPDIR"
if [[ $# == 0 ]]; then
    set -- channel linear inset packing stacking_absent catalogue build_errors sides border diagnostics ancestry decimal index stacking lib lifecycle session queue launch run revision product measure clock turn resources pairs image
fi
for name in "$@"; do
    dir=paint
    if [[ $name == channel ]]; then
        dir=oracle/srgb
    elif [[ -f engine/$name.lsrk ]]; then
        dir=engine
    fi
    result="$TMPDIR/$name.tsv"
    rm -f "$result"
    kmutate "$dir/$name.lsrk" --root . --out "$result" \
        --run "if [ -n \"\${LANE_ROOT:-}\" ]; then . \"\$LANE_ROOT/lane-env.sh\"; fi; python3 -B oracle/mutation.py $name" || {
        status=$?
        # kmutate exits 1 for survivors. Require the fresh report, then
        # compare each such fault with the checked equivalence table.
        if [[ $status != 1 || ! -s $result ]] || ! grep -q $'\tSURVIVED\t' "$result"; then
            exit "$status"
        fi
    }
done
python3 -B oracle/mutation.py --audit "$@"
