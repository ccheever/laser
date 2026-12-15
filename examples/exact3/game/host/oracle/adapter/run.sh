source /home/ccheever/k-port/lanes/game-host/lane-env.sh
set -euo pipefail
here="$LANE_ROOT/laser/examples/exact3/game/host"
cd "$LANE_ROOT/scratch"
python3 "$here/oracle/workspace.py" integrated
python3 "$here/oracle/adapter/prepare.py"
diff -r "$LANE_ROOT/rust/game/host/tests" integrated/host/tests
diff -r "$LANE_ROOT/rust/game/mount" integrated/mount
"$LASER" build adapter.lsrk --release --lean --target=native64 --emit-abi kbindings --static-lib libadapter.a > adapter.log
head -3 adapter.log
export RUSTFLAGS="-L native=$PWD"
cd integrated
for mode in debug release; do
    flags=()
    if [ "$mode" = release ]; then flags+=(--release); fi
    cargo test --offline --locked --target-dir "$CARGO_TARGET_DIR/integrated" -p exact-game-host -p exact-game-mount "${flags[@]}" > "../integrated-$mode.log" 2>&1 || { tail -100 "../integrated-$mode.log"; exit 1; }
    grep 'test result' "../integrated-$mode.log"
done
