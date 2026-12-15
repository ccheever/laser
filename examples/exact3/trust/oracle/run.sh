source /Users/ccheever/k-port/lanes/crypto/lane-env.sh
here="$LANE_ROOT/laser/examples/exact3/trust"
cd "$here"
shared=../data/crypto/oracle
source "$shared/env.sh"
cat lib.lsrk origin.lsrk ../data/crypto/sha512.lsrk field.lsrk ed25519.lsrk parse.lsrk serialize.lsrk threshold.lsrk epoch.lsrk release.lsrk verify.lsrk tests.lsrk >"$s/trust.lsrk"
bash "$shared/join.sh" "$s/trust"
cat oracle/check.rs oracle/parse.rs oracle/packet.rs oracle/direct.rs > "$s/tcheck.rs"
cd "$s"
"$LASER" test trust.lsr
"$LASER" verify trust.lsr --lean >trust.verify
export LASER_CACHE_DIR="$s/laser-cache/trust-$(shasum -a 256 trust.lsr | cut -d" " -f1)"
rm -f "$s/libtrust_k.a"
"$LASER" build trust.lsr --target=native64 --lean --release --emit-abi trustabi --static-lib libtrust_k.a
ring=$(cargo build --manifest-path ref/Cargo.toml --offline --locked --release --message-format=json | python3 -c 'import sys,json; print(next(a["filenames"][0] for a in map(json.loads,sys.stdin) if a.get("target",{}).get("name")=="ring"))')
rustc -O -C lto=thin -C panic=abort --edition=2021 -L dependency="$deps" --extern ring="$ring" --extern exact_trust="$CARGO_TARGET_DIR/release/libexact_trust.rlib" tcheck.rs -L . -lstatic=trust_k -o trust-check
./trust-check
"$LASER" build trust.lsr --target=wasm32 --release --lean -o trust.wasm
node "$here/../data/crypto/oracle/wasm.js" trust.wasm trust
