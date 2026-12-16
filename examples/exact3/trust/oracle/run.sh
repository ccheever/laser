#!/bin/sh
# Replays the vectors in K on the three builds, verifies with Lean, compares
# the native K library with the Rust crate and with ring, and runs wasm32.
here=$(cd "$(dirname "$0")/.." && pwd -P)
shared="$here/../data/crypto/oracle"
CHECK_CRATE=trust
export CHECK_CRATE
. "$shared/env.sh"
cd "$here"
if [ "${1:-}" != bench ]; then
  sh oracle/record.sh
  python3 oracle/replay.py "$s/trust.vectors" "$s/verifytests.lsrk"
fi
cat lib.lsrk origin.lsrk ../data/crypto/sha512.lsrk ../data/crypto/sha256.lsrk field.lsrk ed25519.lsrk parse.lsrk serialize.lsrk threshold.lsrk epoch.lsrk release.lsrk verify.lsrk tests.lsrk >"$s/trust.lsrk"
sh "$shared/join.sh" "$s/trust"
if [ "${1:-}" != bench ]; then
  cat "$s/trust.lsrk" oracle/replay.lsrk "$s/verifytests.lsrk" >"$s/replaytrust.lsrk"
  sh "$shared/join.sh" "$s/replaytrust"
  "$LASER" test "$s/replaytrust.lsr" --native-timeout-ms 3600000
  "$LASER" verify "$s/trust.lsr" --lean >"$s/trust.verify"
fi
cd "$s"
# A cache per source: an object cached before a function became exported
# lacks its symbol.
LASER_CACHE_DIR="$LASER_CACHE_DIR/trust-$(cksum <trust.lsr | tr ' ' -)"
export LASER_CACHE_DIR
rm -f libtrust_k.a
"$LASER" build trust.lsr --target=native64 --lean --release --emit-abi trustabi --static-lib libtrust_k.a
rm -rf ref/kcheck/trustabi
cp -R trustabi ref/kcheck/trustabi
cat "$here/oracle/check.rs" "$here/oracle/parse.rs" "$here/oracle/packet.rs" "$here/oracle/direct.rs" "$here/oracle/bench.rs" >ref/kcheck/main.rs
K_LIB_DIR="$s"
K_LIB_NAME=trust_k
export K_LIB_DIR K_LIB_NAME
if [ "${1:-}" = bench ]; then
  python3 "$shared/pairs.py" "$(kcheck_bin)"
  exit
fi
oracle_cargo run -p exact3-k-kcheck
"$LASER" build replaytrust.lsr --target=wasm32 --release --lean -o trust.wasm
node "$shared/wasm.js" trust.wasm trust
