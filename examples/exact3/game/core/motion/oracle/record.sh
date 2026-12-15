cd "${RUST_TREE:?}/game"
rust_libs() {
    cargo build --offline --locked "$@" -p exact-game-core --message-format=json > "$TMPDIR/cargo.jsonl"
    mapfile -t libs < <(python3 -c 'import json,sys,os; print(*sorted({"-Ldependency="+os.path.dirname(p) for a in map(json.loads,sys.stdin) for p in a.get("filenames",[])}),sep="\n")' < "$TMPDIR/cargo.jsonl")
}
rust_libs
sed -n '/^use /,/^fn track_at_gives/{ /^#\[test\]/d; /^fn track_at_gives/d; p; }' core/tests/sampling.rs > "$TMPDIR/inputs.rs"
sed -n '/^use /,/^fn work_follows_change/{ /^fn work_follows_change/d; /^\/\/\//d; p; }' core/tests/deadlines.rs > "$TMPDIR/bells_input.rs"
record() {
    cp "$here/oracle/$1.rs" "$TMPDIR"
    CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -Awarnings --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" \
        "${libs[@]}" "$TMPDIR/$1.rs" -o "$TMPDIR/$1"
    (cd "$TMPDIR" && "./$1")
}
record record
if [[ ${1:-} == bench ]]; then
    rust_libs --release
    MOTION_ABI="$TMPDIR/abi/motion.rs" rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
        --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" "${libs[@]}" \
        -Lnative="$TMPDIR" -lstatic=motion "$here/oracle/bench.rs" -o "$TMPDIR/bench"
    cd "$TMPDIR"
    exec python3 "$here/oracle/bench.py"
fi
record bells
{
    sed -n '/^use exact_game_core::data;/,/^use exact_game_core::{Curve/p; /^trait Bits/,/^fn check_retarget/{ /^fn check_retarget/d; p; }; /^fn exact_retargets/,/^#\[test\]/{ /^#\[test\]/d; s/(curve: Curve) {/(bytes:\&mut Vec<u8>,curve: Curve) {/; s/check_retarget(/check_retarget(bytes,/; p; }' core/tests/track_phase.rs
    sed -n 's/    let durations = /const DURATIONS: [u32;6] = /p' core/tests/track_phase.rs
} > "$TMPDIR/phase_input.rs"
record phase
cd "$TMPDIR"
