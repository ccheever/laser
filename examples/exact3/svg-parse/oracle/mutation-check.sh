#!/usr/bin/env bash
# Run inside kmutate's temporary copy. No Rust tree is needed.
set -euo pipefail
export D="$PWD"
if [[ ${1:-} == schema ]]; then
    ./join.sh schema > replay.lsrk
    gzip -dc oracle/schema_vector.lsrk.gz >> replay.lsrk
    if [[ -e oracle/schema_tests.lsrk ]]; then cat oracle/schema_tests.lsrk >> replay.lsrk; fi
    source oracle/tools.sh
    exec "$LASER" test replay.lsrk --target=native64
else
    # The frozen words were harvested with arm64 signed-zero ties.
    SVG_TARGET=arm64 ./join.sh > replay.lsrk
    cat tests.lsrk oracle/replay.lsrk >> replay.lsrk
    gzip -dc oracle/vectors.lsrk.gz >> replay.lsrk
fi
"$LASER" build replay.lsrk --target=wasm32 --dev --lean -o replay.wasm
# A loop mutant can lose progress. Bound just execution, never compilation.
python3 - "$(grep -c '^fn test_svg_' replay.lsrk)" <<'PYTHON'
import subprocess, sys
subprocess.run(["node", "oracle/wasm.mjs", sys.argv[1]], check=True, timeout=12)
PYTHON
