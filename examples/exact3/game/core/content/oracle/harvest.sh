# The test modules stay at the pin. Append accessors only to scratch copies.
cp "$GROUP/oracle/"{reference,parts}.rs "$TMPDIR/"
mkdir -p "$TMPDIR/adapter"
cp "$GROUP/oracle/adapter/pack.rs" "$TMPDIR/adapter/"
for name in look_rows look_bake; do
    cat "core/tests/$name.rs" "$GROUP/oracle/$name.rs" > "$TMPDIR/$name.rs"
done
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -A unused -Cdebug-assertions=yes "${libs[@]}" --extern "exact_game_core=$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" "$TMPDIR/reference.rs" -o "$TMPDIR/reference"
