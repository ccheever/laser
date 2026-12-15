source "$(dirname "$0")/env.sh"
"$LASER" build "$S/model.lsrk" --target=native64 --release --lean --emit-abi "$S/abi" > "$S/build.log"
head -3 "$S/build.log"
clang -std=c11 -ffp-contract=off -O3 -c "$S/abi/model.c" -o "$S/model.o"
for test in "$@"; do
  python3 oracle/link.py "$S/ref-artifacts" "oracle/$test.rs" "$S/$test" "$S/model.o"
done
