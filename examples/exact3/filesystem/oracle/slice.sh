set -eu
cat guard.lsrk guard_tests.lsrk > "$TMPDIR/slice.lsrk"
"$LASER" test "$TMPDIR/slice.lsrk"
"$LASER" build guard.lsrk --release --lean --target=native64 --emit-abi "$TMPDIR/guard"
clang -O3 -ffp-contract=off -shared -fPIC "$TMPDIR/guard/guard.c" -o "$TMPDIR/guard.so"
python3 oracle/guard.py
