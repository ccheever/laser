source /Users/ccheever/k-port/lanes/game-math/lane-env.sh
cd "$LANE_ROOT/rust/game"
cargo build --offline --locked --release -p exact-game-math
cd "$O"
source "$here/oracle/compile.sh"
python3 "$here/oracle/harvest.py"
compile_oracle vectors
./vectors
compile_oracle cases
./cases
