#!/bin/bash
set -euo pipefail
cat providers "$GROUP/native_owner.lsrk" > sealed.lsrk
"$LASER" build sealed.lsrk --owner GcLiveSeal --release --lean --emit-abi abi --static-lib libsealed.a
SEALED_ABI="$PWD/abi/sealed.rs" rustc --edition 2021 -O -Lnative=. -lstatic=sealed "$GROUP/oracle/owner.rs" -o owner
./owner | tee owner.count
