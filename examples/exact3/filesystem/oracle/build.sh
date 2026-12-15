set -eu
source /home/ccheever/k-port/lanes/filesystem/lane-env.sh
export TMPDIR="$LANE_ROOT/scratch"
cd "$LANE_ROOT/laser/examples/exact3/filesystem"
bash oracle/join.sh
"$LASER" build "$TMPDIR/fs.lsrk" --release --lean --target=native64 --emit-abi "$TMPDIR/build" "$@" > "$TMPDIR/build.log"
head -3 "$TMPDIR/build.log"
clang -std=c11 -O3 -ffp-contract=off -c "$TMPDIR/build/fs.c" -o "$TMPDIR/fs.o"
ar rcs "$TMPDIR/libkfilesystem.a" "$TMPDIR/fs.o"
bash oracle/prepare.sh
src="$TMPDIR/overlay/filesystem/src"
rm -f "$TMPDIR/overlay/filesystem/build.rs"
cp "$LANE_ROOT/rust/filesystem/src/lib.rs" "$src/lib.rs"
cp oracle/adapter/cli.rs "$src/main.rs"
cp oracle/adapter/host.rs "$src/"
cd "$TMPDIR/overlay"
cargo rustc --offline --locked --release -p exact-filesystem --bin exact-filesystem -- -L "native=$TMPDIR"
cp "$CARGO_TARGET_DIR/release/exact-filesystem" "$TMPDIR/filesystem"
