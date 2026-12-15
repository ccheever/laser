source /Users/ccheever/k-port/lanes/crypto/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/data/crypto"
source oracle/env.sh
bash oracle/record.sh
cat uuid.lsrk stream.lsrk sha512.lsrk digest.lsrk tests.lsrk "$s/replay.lsrk" >"$s/crypto.lsrk"
bash oracle/join.sh "$s/crypto"
cp oracle/check.rs "$s/"
cd "$s"
"$LASER" test crypto.lsr
"$LASER" verify crypto.lsr --lean >crypto.verify
"$LASER" build crypto.lsr --lean --release --target=native64 --emit-abi abi --static-lib libcrypto_k.a
rustc -O -C lto=thin --edition=2021 -C panic=abort -L dependency="$deps" --extern exact_data_crypto="$CARGO_TARGET_DIR/release/libexact_data_crypto.rlib" check.rs -L . -lstatic=crypto_k -o crypto-check
./crypto-check
"$LASER" build crypto.lsr --lean --release --target=wasm32 -o crypto.wasm
node "$LANE_ROOT/laser/examples/exact3/data/crypto/oracle/wasm.js" crypto.wasm crypto
