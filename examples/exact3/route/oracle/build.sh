source "$(dirname "$0")/join.sh"
"$LASER" verify "$S/route.lsrk" --lean > "$S/verify.txt"
grep 'LEAN CHECKED' "$S/verify.txt"
"$LASER" build "$S/route.lsrk" --target=native64 --release --lean --emit-abi "$S/native" > "$S/native.log"
"$CC" -O3 -ffp-contract=off -shared -fPIC "$S/native/route.c" -o "$S/route.dylib"
export LASER_WASM_CC="${LASER_WASM_CC:-$(dirname "$(command -v "$AR")")/clang}"
(cd "$S" && "$LASER" build route.lsrk --target=wasm32 --release --lean > "$S/wasm.log")
