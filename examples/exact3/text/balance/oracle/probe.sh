#!/bin/bash
# kmutate runs in an isolated copy of this directory.
set -eu
if [ -f oracle/join.py ]; then
    python3 oracle/join.py implementation.lsrk
else
    cat layout.lsrk search.lsrk > implementation.lsrk
fi
cat implementation.lsrk tests.lsrk oracle/vectors.lsrk oracle/replay.lsrk > replay.lsrk
"$LASER" build replay.lsrk --target=wasm32 --dev --lean -o replay.wasm
python3 -c 'import subprocess; subprocess.run(["node","oracle/wasm.cjs","replay.wasm"], timeout=10, check=True)'
