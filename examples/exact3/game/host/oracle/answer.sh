# Called from the fresh build directory by check.sh.
export GH_BINDINGS="$GH_WORK/compare/comparison.rs"
(cd "$RUST_TREE/game" && cargo build --offline --locked --release -p exact-game-host \
    --target-dir "$GH_WORK/stock-target" --message-format=json) > stock-artifacts.jsonl
python3 "$H/oracle/link.py" stock
if [[ $mode != bench ]]; then
    ln -s "$RUST_TREE/game/host/tests/stamps" stamps
    cp "$H/oracle/vectors.rs" .
    python3 "$H/oracle/link.py" answers
fi
