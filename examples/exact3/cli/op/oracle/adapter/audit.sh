set -eu
driver="$EXACT3_DIR/engine/wire/oracle"
here="$EXACT3_DIR/cli/op/oracle/adapter"
run_suites() {
  cargo test --offline --locked --release --doc -p exact-op -p exact-governs
  cargo test --offline --locked --release --no-run --message-format=json-render-diagnostics -p exact-op -p exact-governs >bins.jsonl
  status=0
  python3 "$here/run.py" >"$K_ABI/$1.log" || status=$?
  cat "$K_ABI/$1.log"
  # Only the suite runner's explicit test failure is comparable.
  if [ "$status" != 0 ] && [ "$status" != 1 ]; then exit "$status"; fi
  if [ "$status" = 1 ]; then grep -q '^Failed tests:' "$K_ABI/$1.log"; fi
}
run_suites adapter
cd "$K_ABI"
if [ ! -e original/.git/index ]; then
  python3 "$driver/inventory.py" original
fi
cd original
python3 "$driver/workspace.py" op adapter
cp "$here/k_op.rs" cli/governs/tests/
cargo metadata --offline --format-version 1 >metadata.json
run_suites control
python3 "$here/compare.py" "$K_ABI"
