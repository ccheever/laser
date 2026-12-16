#!/bin/sh
# Replays the vectors in K on the three builds, verifies with Lean, compares
# the native K library with the Rust crate, and runs the wasm32 build.
here=$(cd "$(dirname "$0")/.." && pwd -P)
shared="$here/oracle"
CHECK_CRATE=crypto
export CHECK_CRATE
. "$shared/env.sh"
cd "$here"
sh oracle/record.sh
cat uuid.lsrk stream.lsrk sha512.lsrk sha256.lsrk digest.lsrk tests.lsrk "$s/replay.lsrk" >"$s/crypto.lsrk"
sh oracle/join.sh "$s/crypto"
cd "$s"
"$LASER" test crypto.lsr --native-timeout-ms 3600000
"$LASER" verify crypto.lsr --lean >crypto.verify
"$LASER" build crypto.lsr --lean --release --target=native64 --emit-abi abi --static-lib libcrypto_k.a
rm -rf ref/kcheck/abi
cp -R abi ref/kcheck/abi
cp "$here/oracle/check.rs" ref/kcheck/main.rs
K_LIB_DIR="$s" K_LIB_NAME=crypto_k oracle_cargo run -p exact3-k-kcheck
"$LASER" build crypto.lsr --lean --release --target=wasm32 -o crypto.wasm
node "$here/oracle/wasm.js" crypto.wasm crypto
