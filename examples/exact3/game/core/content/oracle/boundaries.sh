# Use the unmodified stock crate, including its private refusal constructors.
. "$GROUP/oracle/refusals.sh"
cp "$GROUP/oracle/boundaries.rs" "$TMPDIR/"
CONTENT_ABI="$TMPDIR/abi/content.rs" rustc --edition 2021 -O "${libs[@]}" \
    --extern "exact_game_core=$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" \
    -Lnative="$TMPDIR" -lstatic=content "$TMPDIR/boundaries.rs" -o "$TMPDIR/boundaries"
"$TMPDIR/boundaries" | tee "$TMPDIR/boundaries.count"
CONTENT_ABI="$TMPDIR/abi/content.rs" rustc --edition 2021 -O "${libs[@]}" \
    --extern "exact_game_core=$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" \
    -Lnative="$TMPDIR" -lstatic=content "$GROUP/oracle/owned.rs" -o "$TMPDIR/owned"
"$TMPDIR/owned" | tee "$TMPDIR/owned.count"
