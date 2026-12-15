#!/usr/bin/env bash
set -euo pipefail
ulimit -t 25
cp vendor/base/order.lsrk shared/
cd shared
cat nodes_api.lsrk oracle/nodes.lsrk > cases.lsrk
"$LASER" build cases.lsrk --release --lean --target=wasm32 -o cases.wasm
node oracle/tests.js
