#!/bin/bash
set -eu
export VIEWS="$PWD"
cd "$TMPDIR/integrated/game"
cargo build --offline --locked --release -p exact-game-core --message-format=json > "$TMPDIR/cargo.jsonl"
libs=()
while IFS= read -r arg; do libs+=("$arg"); done < <(python3 "$VIEWS/oracle/libs.py" "$TMPDIR/cargo.jsonl")
{ echo '{'; sed -nE 's/.*assert_eq!\(pixels\(([^)]*)\),.*/pixels(\1);/p' core/tests/render.rs; echo '}'; } > "$TMPDIR/sizes.rs"
if [[ ${1:-check} == bench ]]; then
    { echo "fn rust_pixels(p:f32, scale:f32)->u32{"; sed -n "/let pixels = |points:/s/self.scale/scale/p" core/src/view.rs; echo "pixels(p)}"; } > "$TMPDIR/pixel.rs"
    VIEWS_ABI="$TMPDIR/abi/views.rs" rustc --edition 2021 -O -C overflow-checks=yes "$VIEWS/oracle/bench.rs" \
        --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" "${libs[@]}" -Lnative="$TMPDIR" -lstatic=views -o "$TMPDIR/bench"
    cd "$TMPDIR"
    python3 "$VIEWS/oracle/bench.py" | tee "$TMPDIR/bench.csv"
    exit
fi
test "$(grep -c ^pixels "$TMPDIR/sizes.rs")" = 3
{ echo "impl Columns {"; sed -n "/pub fn copy_audit(/,/^    }/p" core/src/sim/presentation.rs; echo "}"; } > "$TMPDIR/audit.rs"
python3 "$VIEWS/oracle/observations.py" > "$TMPDIR/observations.rs"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes "$VIEWS/oracle/record.rs" \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" -o "$TMPDIR/record"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 --cfg reference "$VIEWS/oracle/adapter/probe.rs" \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" "${libs[@]}" -o "$TMPDIR/reference"
"$TMPDIR/reference" > "$TMPDIR/turns.rust" 2> "$TMPDIR/reference.log" || { cat "$TMPDIR/reference.log"; exit 1; }
cd "$TMPDIR"
./record > vectors
