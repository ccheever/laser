source /home/ccheever/k-port/lanes/api-small/lane-env.sh
set -eu
d="$LANE_ROOT/scratch/sv"
mkdir -p "$d"
cat evidence.lsrk receipt_tests.lsrk >"$d/sv.lsrk"
"$LASER" test "$d/sv.lsrk"
"$LASER" build "$d/sv.lsrk" --release --lean --target=native64 --emit-abi "$d" --static-lib "$d/libsv.a"
cp oracle/{Cargo.toml,Cargo.lock} "$d/"
cp oracle/slice.rs "$d/main.rs"
cd "$d"
cargo rustc --release --offline --locked -- -L "$d" -l static=sv
"$CARGO_TARGET_DIR/release/sv-oracle"
