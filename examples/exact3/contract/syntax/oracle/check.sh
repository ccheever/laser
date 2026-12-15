#!/usr/bin/env bash
set -euo pipefail
source "$LANE_ROOT/lane-env.sh"
export TMPDIR="$LANE_ROOT/scratch"
src="$LANE_ROOT/laser/examples/exact3/contract/syntax"
here=$(mktemp -d "$TMPDIR/syntax.XXXXXXXX")
echo "$here"
cd "$LANE_ROOT/rust"
cargo build --offline --locked --release -p contract-syntax
cd "$here"
cat "$src"/shared.lsrk "$src"/shared/{tree,support}.lsrk "$src"/lex/grammar_table.lsrk > syntax.lsrk
cat syntax.lsrk "$src"/lex/tests.lsrk > cases.lsrk
"$LASER" test cases.lsrk
"$LASER" verify syntax.lsrk --lean --target=native64 > verify.log
grep "LEAN " verify.log
export K_ABI="$here/abi"
"$LASER" build syntax.lsrk --release --lean --target=native64 --emit-abi "$K_ABI" --static-lib "$here/libsyntax.a"
cd "$LANE_ROOT/rust"
deps=()
for dir in "$CARGO_TARGET_DIR"/release/{deps,build/*/*/out}; do
    if [[ -d "$dir" ]]; then deps+=(-L "dependency=$dir"); fi
done
rustc --edition 2024 -O -C panic=abort "$src/oracle/compare.rs" "${deps[@]}" \
    --extern "contract_syntax=$CARGO_TARGET_DIR/release/libcontract_syntax.rlib" -L "$here" -l static=syntax -o "$here/compare"
cd "$here"
./compare
"$LASER" build syntax.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_known_unit_static
node "$src/oracle/wasm.js"
sed 's/px/zz/1' syntax.lsrk > mutant.lsrk
cat "$src"/lex/tests.lsrk >> mutant.lsrk
if "$LASER" test mutant.lsrk > mutant.log 2>&1; then
    echo "missed unit mutation"
    exit 1
fi
grep -q "FAIL test_cs_unit_suffixes" mutant.log
cat mutant.log
