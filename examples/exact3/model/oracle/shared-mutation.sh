set -euo pipefail
d="${TRIAL_DIR:-$PWD/trial-shared}"
mkdir -p "$d"
cp shared/*.lsrk shared/tests/client.lsrk "$d/"
if [[ $1 == fast || ! -s "$d/client.wasm" ]]; then
    "$LASER" build "$d/client.lsrk" --dev --lean --target=wasm32 -o "$d/client.wasm"
    node oracle/shared.js "$d/client.wasm"
fi
if [[ $1 == full ]]; then
    "$LASER" test "$d/client.lsrk" --json
fi
