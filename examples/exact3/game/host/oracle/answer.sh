source /home/ccheever/k-port/lanes/game-host/lane-env.sh
set -eu
cd "$LANE_ROOT/rust/game"
cargo build --offline --locked --release -p exact-game-host
deps="$CARGO_TARGET_DIR/release"
gpu=$(find "$deps" -name 'libexact_gpu_device-*.rlib' -print -quit)
work="$LANE_ROOT/scratch"
ln -sfn "$PWD/host/tests/stamps" "$work/stamps"
cp "$LANE_ROOT/laser/examples/exact3/game/host/oracle/vectors.rs" "$work"
rustc --edition 2021 -Awarnings -O -C overflow-checks=yes -L "dependency=$(dirname "$gpu")" --extern "exact_gpu_device=$gpu" --extern "exact_game_host=$deps/libexact_game_host.rlib" "$work/vectors.rs" -o "$work/vectors"
cd "$work"
./vectors
ls -lh answers
