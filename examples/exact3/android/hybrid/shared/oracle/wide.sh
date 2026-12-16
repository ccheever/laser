#!/usr/bin/env bash
set -euo pipefail
ulimit -t 25
cp vendor/base/order.lsrk shared/
cd shared
case "${1:-}" in
    rollover|chunks|issue|outbound|dispatch) cat "${1}_api.lsrk" "oracle/${1}.lsrk" > cases.lsrk ;;
    *) exit 2 ;;
esac
if [[ "${2:-}" == full ]]; then exec "$LASER" test cases.lsrk; fi
"$LASER" build cases.lsrk --release --lean --target=wasm32 -o cases.wasm
node oracle/tests.js
