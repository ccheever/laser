source "$LANE_ROOT/lane-env.sh"
export D="$LANE_ROOT/laser/examples/exact3/game/input" R="$LANE_ROOT/rust/game" W="$LANE_ROOT/scratch"
export TMPDIR="$W"
linkers=$(cd "$R" && echo "$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld")
mkdir -p "$W/bin"
ln -sf "$linkers/wasm-ld" "$W/bin/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
export PATH="$W/bin:$linkers:$PATH"
compile_oracle() (
    cd "$R"
    local dirs=() lib
    while read -r lib; do dirs+=(-L "dependency=$lib"); done < <(find "$CARGO_TARGET_DIR/release" -type d \( -name out -o -name deps \))
    for name in input core data; do
        lib=$(find "$CARGO_TARGET_DIR/release" -name "libexact_game_$name-*.rlib" -print -quit)
        dirs+=(--extern "exact_game_$name=$lib")
    done
    rustc --edition=2021 -O -C overflow-checks=yes "${dirs[@]}" -L "$W" "$@"
)
