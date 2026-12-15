source "$LANE_ROOT/lane-env.sh"
here="$PWD"
cat vendor/math/tokens.rs > "$S/tokens.rs"
sed -n '/^exact_game_math::shader_fns!/,$p' "$R/../core/src/sampling.rs" | sed 's/^exact_game_math:://' >> "$S/tokens.rs"
(cd "$R"; rustc --edition 2021 "$S/tokens.rs" -o "$S/tokens")
"$S/tokens" > "$S/sampling.def"
cat vendor/data/{types,text,digest,codec}.lsrk vendor/math/{types,shader_fns,shaders/expand}.lsrk > "$S/expand.lsrk"
(cd "$S"
 "$LASER" build expand.lsrk --lean --release --target=wasm32 -o expand.wasm
 node "$here/vendor/math/shaders/build.mjs")
