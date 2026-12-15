source "$(dirname "$0")/env.sh"
cat verdict.lsrk oracle/verdict.lsrk > "$S/verdict.lsrk"
"$LASER" test "$S/verdict.lsrk" --json
"$LASER" build "$S/verdict.lsrk" --lean --target=native64 --release --emit-abi "$S/abi"
clang -ffp-contract=off -O3 -c "$S/abi/verdict.c" -o "$S/verdict.o"
python3 oracle/link.py "$S/ref-artifacts" oracle/verdict.rs "$S/verdict" "$S/verdict.o"
"$S/verdict"
sed 's/verdict==15/verdict==16/' "$S/verdict.lsrk" > "$S/spend.lsrk"
if "$LASER" test "$S/spend.lsrk" --json > "$S/spend.log" 2>&1; then exit 1; fi
grep '"failed":1' "$S/spend.log"
