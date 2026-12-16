cat "$RUST_TREE/game/core/tests/content_initialisers.rs" "$GROUP/oracle/loads.rs" > "$TMPDIR/loads.rs"
CONTENT_ABI="$TMPDIR/abi/content.rs" CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -Aunused -Cdebug-assertions=yes "${libs[@]}" \
    --extern "exact_game_core=$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" \
    -Lnative="$TMPDIR" -lstatic=content "$TMPDIR/loads.rs" -o "$TMPDIR/loads"
"$TMPDIR/loads" | tee "$TMPDIR/loads.count"
