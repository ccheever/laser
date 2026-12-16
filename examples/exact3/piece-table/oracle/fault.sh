if [ -n "${CHECK_ENV:-}" ]; then source "$CHECK_ENV"; fi
set -eu
source oracle/env.sh
work=$(mktemp -d "$TMPDIR/replay.XXXXXX")
trap 'rm -rf "$work"' EXIT
python3 oracle/join.py "$work"
if [ "$#" -gt 0 ]; then python3 oracle/focus.py "$work/replay.lsrk" "$1"; fi
"$LASER" build "$work/replay.lsrk" --lean --dev --target=wasm32 --wasm-ld-arg -z --wasm-ld-arg stack-size=2097152 -o "$work/test.wasm"
node oracle/wasm.js "$work/test.wasm"
