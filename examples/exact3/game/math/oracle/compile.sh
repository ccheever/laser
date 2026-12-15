source /Users/ccheever/k-port/lanes/game-math/lane-env.sh
# Sourced from check.sh after the reference build.
deps=()
for dir in "$CARGO_TARGET_DIR"/release/build/*/*/out "$CARGO_TARGET_DIR"/release/deps; do
    if [[ -d $dir ]]; then deps+=(-L "dependency=$dir"); fi
done
data=$(find "$CARGO_TARGET_DIR/release" -name "libexact_game_data-*.rlib" | head -1)
compile_oracle() {
    local name="$1"
    shift
    (cd "$LANE_ROOT/rust/game"
     rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 "${deps[@]}" \
        --extern exact_game_data="$data" --extern exact_game_math="$CARGO_TARGET_DIR/release/libexact_game_math.rlib" \
        "$here/oracle/$name.rs" "$@" -o "$O/$name")
}
