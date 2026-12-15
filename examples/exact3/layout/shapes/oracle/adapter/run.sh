source "$LANE_ROOT/lane-env.sh"
set -euo pipefail
cd "$LANE_ROOT/laser/examples/exact3/layout/shapes"
d="$LANE_ROOT/scratch"
export TMPDIR="$d" SHAPE_ABI="$d/native"
python3 oracle/adapter/workspace.py
cd "$d/integrated"
digest=$(shasum -a 256 "$SHAPE_ABI/library.o" | cut -d' ' -f1)
cp "$SHAPE_ABI/library.o" "$SHAPE_ABI/$digest.o"
export RUSTFLAGS="-C link-arg=$SHAPE_ABI/$digest.o"
export RUSTDOCFLAGS="$RUSTFLAGS"
for package in exact-layout-shapes exact-layout-block; do
    log="$d/$package.log"
    if ! cargo test --offline --locked -p "$package" -- --nocapture --test-threads=1 > "$log" 2>&1; then
        cat "$log"
        exit 1
    fi
    grep 'test result:' "$log"
    grep -c 'shapes-k band' "$log"
done
