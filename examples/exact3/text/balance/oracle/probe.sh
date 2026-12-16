#!/bin/bash
# kmutate runs in an isolated copy of this directory.
set -eu
run_wasm() {
    python3 -c 'import subprocess, sys; subprocess.run(["node","oracle/wasm.cjs",sys.argv[1]], timeout=10, check=True)' "$1"
}
cp shared/balance.lsrk balance.lsrk
if [ "${1:-}" = vectors ]; then
    cat balance.lsrk oracle/vectors.lsrk oracle/replay.lsrk > replay.lsrk
else
    cp oracle/client.lsrk client.lsrk
    "$LASER" build client.lsrk --target=wasm32 --dev --lean -o client.wasm
    run_wasm client.wasm
    cat balance.lsrk tests.lsrk oracle/vectors.lsrk oracle/replay.lsrk > replay.lsrk
fi
"$LASER" build replay.lsrk --target=wasm32 --dev --lean -o replay.wasm
run_wasm replay.wasm
