set -euo pipefail
source "$JA_ROOT/oracle/join.sh"
cd "$TMPDIR"
"$LASER" check admit.lsrk --target=native64
"$LASER" verify admit.lsrk --lean --target=native64 > proof.log
"$LASER" verify admit.lsrk --lean --target=wasm32 > wasm-proof.log
"$LASER" build admit.lsrk --lean --target=native64 --release --emit-abi full >full.log
head -3 full.log
"$LASER" build admit.lsrk --lean --target=wasm32 --release
