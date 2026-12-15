# Sourced from the selected crate.
mode=$1
common="$X/store/api/oracle"
: "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}" "${LASER:?}" "${LASER_LEAN_CHECK:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd)
export LASER_CACHE_DIR=$(cd "$LASER_CACHE_DIR" && pwd)
export RUST_TEST_THREADS=3
if [ "$mode" != k ]; then
    : "${RUST_TREE:?set RUST_TREE to the Exact3 checkout}"
    RUST_TREE=$(cd "$RUST_TREE" && pwd)
fi
S="$CARGO_TARGET_DIR/exact3-$id"
mkdir -p "$S"
export TMPDIR="$S"
cd "$S"
source "$common/run.sh"
if [ "$id" = gd ]; then
    (source "$dir/oracle/names.sh") | tee "$id-names.log"
fi
(source "$dir/oracle/adapter/run.sh") 2>&1 | tee "$id-integration.log"
python3 "$common/evidence.py" "$id" "$dir" "$wasm"
echo "Evidence written to $S/evidence.json"
if [ "$mode" = bench ]; then python3 "$common/time.py" "$id"; fi
