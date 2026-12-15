set -eu
source /home/ccheever/k-port/lanes/filesystem/lane-env.sh
export TMPDIR="$LANE_ROOT/scratch"
cd "$LANE_ROOT/laser/examples/exact3/filesystem"
bash oracle/join.sh
"$LASER" build "$TMPDIR/fs.lsrk" --release --lean --target=native64 --emit-abi "$TMPDIR/build" "$@" > "$TMPDIR/build.log"
head -3 "$TMPDIR/build.log"
clang -std=c11 -O3 -ffp-contract=off -I"$TMPDIR/build" "$TMPDIR/build/fs.c" linux.c -o "$TMPDIR/filesystem"
