cd "$TMPDIR/integrated/game"
cargo test --offline --locked -p exact-game-core --test suite --no-run --message-format=json > "$TMPDIR/suite.jsonl"
cd "$TMPDIR"
CARGO_PKG_NAME=exact-game-core python3 "$VIEWS/oracle/adapter/render.py" | tee render.log
