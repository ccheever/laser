set -euo pipefail
# The same reference executable linked through the bridge.
python3 oracle/adapter/overlay.py
python3 oracle/adapter/controls.py
export CARGO_PKG_NAME=exact-game-post
rustc -C debug-assertions=no --edition 2021 --crate-type lib --crate-name exact_game_post "@$W/args" \
    -L "$W" -lstatic=gp -lstatic=store -lstatic=stage -o "$W/libadapter.rlib" "$W/tree/game/post/src/lib.rs"
sed "s|^exact_game_post=.*|exact_game_post=$W/libadapter.rlib|" "$W/args" >"$W/adapter.args"
rustc --edition 2021 "@$W/adapter.args" oracle/reference.rs -o "$W/linktest"
"$W/linktest" >"$W/linked"
cmp "$W/linked" oracle/vectors
