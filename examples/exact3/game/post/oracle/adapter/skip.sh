set -euo pipefail
# A bridge which forwards the input instead of calling K must differ.
mkdir -p "$W/skip"
cp -R "$W/tree/game/post/src" "$W/skip/"
python3 - <<'PY'
from pathlib import Path
import os
p=Path(os.environ['W'])/'skip/src/builtins.rs'
s=p.read_text()
call='crate::bindings::gp_tone(self as u32,x).unwrap()'
assert s.count(call)==1
p.write_text(s.replace(call,'x'))
PY
export CARGO_PKG_NAME=exact-game-post
rustc -C debug-assertions=no --edition 2021 --crate-type lib --crate-name exact_game_post "@$W/args" \
    -L "$W" -lstatic=gp -lstatic=store -lstatic=stage -o "$W/skip/libadapter.rlib" "$W/skip/src/lib.rs"
sed "s|^exact_game_post=.*|exact_game_post=$W/skip/libadapter.rlib|" "$W/args" >"$W/skip.args"
rustc --edition 2021 "@$W/skip.args" oracle/reference.rs -o "$W/skiptest"
"$W/skiptest" >"$W/skipped"
if cmp -s "$W/skipped" oracle/vectors; then echo "skipped adapter passed"; exit 1; fi
