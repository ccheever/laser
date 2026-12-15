set -eu
python3 oracle/adapter/build.py
cd "$S/integrated"
export CARGO_TARGET_DIR="$S/adapter-target"
cargo metadata --offline --format-version 1 > "$S/adapter-metadata.json"
cargo test --release --offline --locked --no-fail-fast -p exact-collection-api -p exact-collection > "$S/adapter.log" 2>&1
grep 'test result' "$S/adapter.log"
cargo test --release --offline --locked --no-run -p exact-collection-api --message-format=json > "$S/integrated.jsonl"
cd - >/dev/null
python3 oracle/adapter/bypass.py
