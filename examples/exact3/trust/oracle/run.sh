source /Users/ccheever/k-port/lanes/crypto/lane-env.sh
here="$LANE_ROOT/laser/examples/exact3/trust"
cd "$here"
shared=../data/crypto/oracle
source "$shared/env.sh"
cat origin.lsrk tests.lsrk >"$s/trust.lsrk"
bash "$shared/join.sh" "$s/trust"
cp oracle/check.rs "$s/tcheck.rs"
cd "$s"
"$LASER" test trust.lsr
"$LASER" verify trust.lsr --lean >trust.verify
"$LASER" build trust.lsr --target=native64 --lean --release --emit-abi trustabi --static-lib libtrust_k.a
rustc -O -C lto=thin -C panic=abort --edition=2021 -L dependency="$deps" --extern exact_trust="$CARGO_TARGET_DIR/release/libexact_trust.rlib" tcheck.rs -L . -lstatic=trust_k -o trust-check
./trust-check
"$LASER" build trust.lsr --target=wasm32 --release --lean -o trust.wasm
node "$here/../data/crypto/oracle/wasm.js" trust.wasm trust
