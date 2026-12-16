if [ -n "${CHECK_ENV:-}" ]; then source "$CHECK_ENV"; fi
set -eu
source oracle/env.sh
work=$(mktemp -d "$TMPDIR/replay.XXXXXX")
trap 'rm -rf "$work"' EXIT
python3 oracle/join.py "$work"
if [ "$#" -gt 0 ]; then python3 oracle/focus.py "$work/wasm_replay.lsrk" "$1"; fi
"$LASER" build "$work/wasm_replay.lsrk" --lean --dev --target=wasm32 -o "$work/test.wasm"
node oracle/wasm.js "$work/test.wasm"
