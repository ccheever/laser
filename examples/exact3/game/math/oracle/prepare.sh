cd "$RUST_TREE/game"
cargo build --offline --locked --release -p exact-game-math --message-format=json > "$O/artifacts.jsonl"
cd "$O"
source "$here/oracle/compile.sh"
python3 "$here/oracle/harvest.py"
compile_oracle vectors
./vectors
compile_oracle cases
./cases
compile_oracle audit
./audit
