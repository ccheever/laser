cd "$RUST_TREE/game"
cat "$here/oracle/adapter/tokens.rs" > "$O/tokens.rs"
sed -n '/^exact_game_math::shader_fns!/,$p' core/src/sampling.rs | sed 's/^exact_game_math:://' >> "$O/tokens.rs"
rustc --edition 2021 "$O/tokens.rs" -o "$O/tokens"
"$O/tokens" > "$O/sampling.def"
cd "$O"
cmp sampling.def "$here/shaders/sampling.def"
sed -n '/^exact_game_math::shader_fns!/,$p' "$RUST_TREE/game/core/src/sampling.rs" > sampling.rs
