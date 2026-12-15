set -eu
source /home/ccheever/k-port/lanes/filesystem/lane-env.sh
export TMPDIR="$LANE_ROOT/scratch"
cd "$LANE_ROOT/laser/examples/exact3/filesystem"
cat guard.lsrk guard_tests.lsrk > "$TMPDIR/slice.lsrk"
"$LASER" test "$TMPDIR/slice.lsrk"
"$LASER" build guard.lsrk --release --lean --target=native64 --emit-abi "$TMPDIR/guard"
clang -O3 -ffp-contract=off -shared -fPIC "$TMPDIR/guard/guard.c" -o "$TMPDIR/guard.so"
python3 oracle/guard.py
