set -eu
source "$LANE_ROOT/lane-env.sh"
driver="$LANE_ROOT/laser/examples/exact3/engine/wire/oracle"
here="$LANE_ROOT/laser/examples/exact3/cli/op/oracle/adapter"
run_suites() {
  cargo test --offline --locked --release --doc -p exact-op -p exact-governs
  cargo test --offline --locked --release --no-run --message-format=json-render-diagnostics -p exact-op -p exact-governs >bins.jsonl
}
run_suites
status=0
python3 "$here/run.py" >"$K_ABI/adapter.log" || status=$?
cat "$K_ABI/adapter.log"
if [ "$status" != 0 ]; then
  # Run the very same binaries' test sources with Rust bodies as a control.
  cd "$K_ABI"
  if [ ! -e original/.git/index ]; then
    mkdir -p original
    cp -cR "$LANE_ROOT/rust/." original/
    git -C original init -q
    git -C original add -f -- .
  fi
  cd original
  python3 "$driver/workspace.py" op adapter
  cp "$here/k_op.rs" cli/governs/tests/
  cargo metadata --offline --format-version 1 >metadata.json
  run_suites
  control=0
  python3 "$here/run.py" >"$K_ABI/control.log" || control=$?
  echo "Rust control exit $control, adapter exit $status"
  for mode in control adapter; do
    echo "$mode"
    grep -E '^Running |^test result:|^Failed tests:' "$K_ABI/$mode.log" || true
  done
fi
exit "$status"
