#!/bin/bash
set -euo pipefail
"$LASER" build session.lsrk --lean --target=native64 --release --emit-abi abi --static-lib libsession.a
CONTENT_ABI="$PWD/abi/session.rs" rustc --edition 2021 -O -Lnative=. -lstatic=session oracle/session.rs -o session-model
./session-model
