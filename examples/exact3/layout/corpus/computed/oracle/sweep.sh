#!/usr/bin/env bash
if [[ -f "${LANE_ROOT:-}/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
cd "$(dirname "$0")/.."
export LC_ORACLE="$(cd ../oracle && pwd)"
export TMPDIR="$CARGO_TARGET_DIR/layout-computed-mutations"
mkdir -p "$TMPDIR"
export LA_WASM_CLANG="${LASER_WASM_CC:-clang}" LASER_WASM_CC="$LC_ORACLE/wasm-cc.sh"
for file in "$@"; do
    export LC_SAMPLE_FILE="$file"
    export LC_WITNESSES="$(mktemp -d "$TMPDIR/witness.XXXXXXXX")"
    printf '%s\n' "$LC_WITNESSES" > "$TMPDIR/$file.dir"
    # Seed 1 mutates the range token in decimal into invalid syntax.
    export LC_SAMPLE_SEED=1
    if [[ $file == decimal.lsrk ]]; then LC_SAMPLE_SEED=2; fi
    export LC_SAMPLE_SEED="${SAMPLE_SEED:-$LC_SAMPLE_SEED}"
    (cd .. && PYTHONPATH="$LC_ORACLE" python3 -B computed/oracle/samples.py begin)
    status=0
    kmutate "$file" --root . --seed "$LC_SAMPLE_SEED" --max "${MUTATIONS:-4}" --jobs 2 --timeout 600 --out "$TMPDIR/$file.tsv" \
        --fast 'python3 -B oracle/mutant.py fast' --run 'python3 -B oracle/mutant.py' || status=$?
    if (( status > 1 )); then exit "$status"; fi
    (cd .. && PYTHONPATH="$LC_ORACLE" python3 -B computed/oracle/samples.py record "$file")
done
