set -eu
d="$OUT_DIR"
cat types.lsrk lib.lsrk distribution.lsrk >"$d/lib.lsrk"
cat "$d/lib.lsrk" arithmetic.lsrk distribution_tests.lsrk seeded_float_sum.lsrk >"$d/check.lsrk"
"$LASER" test "$d/check.lsrk" --target=native64 --json >"$d/tests.json"
cat "$d/tests.json"
"$LASER" build "$d/lib.lsrk" --release --lean --target=native64 --emit-abi "$d" --json >"$d/build.json"
"$CC" -O3 -fPIC -ffp-contract=off -c "$d/lib.c" -o "$d/lib.o"
