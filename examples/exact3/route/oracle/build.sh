source /Users/ccheever/k-port/lanes/route/lane-env.sh
source oracle/join.sh
"$LASER" verify "$S/route.lsrk" --lean > "$S/verify.txt"
grep 'LEAN CHECKED' "$S/verify.txt"
"$LASER" build "$S/route.lsrk" --target=native64 --release --lean --emit-abi "$S/native" > "$S/native.log"
clang -O3 -ffp-contract=off -dynamiclib "$S/native/route.c" -o "$S/route.dylib"
export LASER_WASM_CC=/opt/homebrew/opt/llvm/bin/clang
(cd "$S" && "$LASER" build route.lsrk --target=wasm32 --release --lean > "$S/wasm.log")
