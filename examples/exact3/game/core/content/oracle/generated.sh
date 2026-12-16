CARGO_PKG_NAME=exact-game-core CONTENT_ABI="$TMPDIR/abi/content.rs" rustc --edition 2021 -O -Cdebug-assertions=yes "${libs[@]}" \
    --extern "exact_game_core=$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" \
    -Lnative="$TMPDIR" -lstatic=content "$GROUP/oracle/generated.rs" -o "$TMPDIR/generated"
"$TMPDIR/generated" | tee "$TMPDIR/generated.count"
. "$GROUP/oracle/loads.sh"
