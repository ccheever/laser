#!/bin/bash
source /Users/ccheever/k-port/lanes/grants/lane-env.sh
set -eu
S="$LANE_ROOT/scratch"
export TMPDIR="$S"
cd "$LANE_ROOT/laser/examples/exact3/grants"
export SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk
cat sha256.lsrk text.lsrk local.lsrk paths.lsrk process.lsrk presence.lsrk vocabulary.lsrk codec.lsrk origin.lsrk sets.lsrk subsumes.lsrk > "$S/grants.lsrk"
cat "$S/grants.lsrk" *_tests.lsrk > "$S/test.lsrk"
case ${1:-all} in
 check) exec "$LASER" check "$S/test.lsrk" ;;
 test) exec "$LASER" test "$S/test.lsrk" --target=native64 ;;
esac
"$LASER" test "$S/test.lsrk" --target=native64
"$LASER" verify "$S/grants.lsrk" --lean --target=native64 > "$S/lean.log"
"$LASER" build "$S/grants.lsrk" --target=native64 --release --lean --emit-abi "$S/native"
clang -std=c11 -ffp-contract=off -O3 -c "$S/native/grants.c" -o "$S/grants.o"
mkdir -p "$S/oracle"
cp oracle/{Cargo.toml,*.rs} "$S/oracle/"
cp oracle/Cargo.lock "$S/oracle/"
cd "$LANE_ROOT/rust"
cargo rustc --offline --locked --manifest-path "$S/oracle/Cargo.toml" --release -- -C link-arg="$S/grants.o"
"$CARGO_TARGET_DIR/release/grants-oracle"
