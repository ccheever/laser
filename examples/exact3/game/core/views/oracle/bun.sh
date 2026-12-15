# The game's bun-pin module names this installation for older PATH Bun.
# Resolve it before the K build so an incompatible override fails early.
pin=$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["packageManager"].split("@")[1])' "$RUST_TREE/package.json")
if [[ -z ${BUN:-} ]]; then
    BUN=bun
    if [[ -x "${HOME}/.bun-$pin/bin/bun" ]]; then BUN="$HOME/.bun-$pin/bin/bun"; fi
fi
if ! BUN=$(command -v "$BUN"); then
    echo "Set BUN to the workspace Bun $pin executable or install it on PATH" >&2
    exit 1
fi
BUN=$(realpath "$BUN")
export BUN
"$BUN" "$RUST_TREE/game/web/bun-pin.mjs"
export PATH="$(dirname "$BUN"):$PATH"
