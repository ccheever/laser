set -eu
mkdir -p "$S"
export TMPDIR="$S"
export PATH="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld:$PATH"
cat selector{,_tests}.lsrk >"$S/selector.lsrk"
"$LASER" test "$S/selector.lsrk"
"$LASER" build selector.lsrk --target=native64 --release --lean --emit-abi "$S/sel" --static-lib "$S/libsel.a"
rustc --edition 2021 -O -C panic=abort -L dependency="$CARGO_TARGET_DIR/release/deps" --extern exact_store_reader="$CARGO_TARGET_DIR/release/libexact_store_reader.rlib" -L "$S" -lstatic=sel oracle/selector.rs -o "$S/checkselector"
"$S/checkselector"
