source "$(dirname "$0")/env.sh"
"$LASER" build "$S/model.lsrk" --target=native64 --release --lean --emit-abi "$S/abi" > "$S/build.log"
head -3 "$S/build.log"
clang -std=c11 -ffp-contract=off -O3 -c "$S/abi/model.c" -o "$S/model.o"
for test in "$@"; do
  rustc --edition=2024 -O "oracle/$test.rs" --extern exact_model="$CARGO_TARGET_DIR/release/libexact_model.rlib" -L "$CARGO_TARGET_DIR/release/deps" -C "link-arg=$S/model.o" -o "$S/$test"
done
