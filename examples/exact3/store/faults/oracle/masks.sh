set -eu
export TMPDIR="$S"
export PATH="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld:$PATH"
cat masks{,_tests}.lsrk >"$S/masks.lsrk"
"$LASER" test "$S/masks.lsrk"
"$LASER" build masks.lsrk --target=native64 --release --lean --emit-abi "$S/masks" --static-lib "$S/libmasks.a"
rustc --edition 2021 -O -C panic=abort -L dependency="$CARGO_TARGET_DIR/release/deps" --extern exact_store_faults="$CARGO_TARGET_DIR/release/libexact_store_faults.rlib" -L "$S" -lstatic=masks oracle/masks.rs -o "$S/checkmasks"
"$S/checkmasks"
