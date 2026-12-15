# The main suites do not submit development command payloads or decode
# the outer LookPart. Exercise those APIs from their actual caller.
cargo test --offline --locked -p exact-game-scene-text --lib --test development --test look_part -- --test-threads=2 > "$TMPDIR/scene-text.log" 2>&1 || {
    tail -45 "$TMPDIR/scene-text.log"
    exit 1
}
grep '^test result:' "$TMPDIR/scene-text.log"
