#!/usr/bin/env bash
set -euo pipefail
export Q="$(cd "$(dirname "$0")" && pwd -P)"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(realpath "$CARGO_TARGET_DIR")" LASER_CACHE_DIR="$(realpath "$LASER_CACHE_DIR")"
export TMPDIR="$(mktemp -d "$CARGO_TARGET_DIR/queue.XXXXXXXX")" PYTHONDONTWRITEBYTECODE=1
case ${1:-check} in
    check|bench) export RUST_TREE="$(realpath "${RUST_TREE:?}")" ;;
    build|mutate) ;;
    *) echo "Usage: check.sh [build|bench|mutate]" >&2; exit 2 ;;
esac
echo "Queue scratch $TMPDIR"
cd "$TMPDIR"
python3 "$Q/oracle/join.py" >queue.lsrk
for target in native64 wasm32; do
    "$LASER" verify queue.lsrk --lean --target="$target" --json >"$target.json"
done
"$LASER" build queue.lsrk --lean --release --target=native64 --emit-abi abi --static-lib libqueue.a >build.log
"$LASER" build queue.lsrk --lean --release --target=wasm32 -o queue.wasm
[[ ${1:-check} != build ]] || exit 0
if [[ ${1:-check} == bench ]]; then
    bash "$Q/oracle/bench.sh"
    exit 0
fi
if [[ ${1:-check} == mutate ]]; then
    cp "$Q"/oracle/{admissions,guards,traces,normalized}.txt .
    bash "$Q/oracle/test.sh"
    bash "$Q/oracle/faults.sh"
    exit 0
fi
# Follow the workspace's bun-pin.mjs convention when the pinned
# installation exists. Otherwise use the caller's Bun on PATH.
bun_pin=$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["packageManager"].split("@")[1])' "$RUST_TREE/package.json")
if [[ -n ${HOME:-} && -x "$HOME/.bun-$bun_pin/bin/bun" ]]; then
    export PATH="$HOME/.bun-$bun_pin/bin:$PATH"
fi
bash "$Q/oracle/stock.sh"
# Keep the independent Cargo builds single-job. They have separate
# scratch trees, flag sets and target directories.
python3 "$Q/oracle/tree.py" adapter
cp "$Q/oracle/admissions.txt" .
bash "$Q/oracle/harvest.sh" &
observe=$!
bash "$Q/oracle/adapter/run.sh" &
integrate=$!
trap 'wait' EXIT
bash "$Q/oracle/test.sh"
python3 "$Q/oracle/mutations.py"
bash "$Q/oracle/wasm.sh"
bash "$Q/oracle/generated.sh"
bash "$Q/oracle/adapter/contacts.sh"
wait "$observe"
wait "$integrate"
bash "$Q/oracle/bypass.sh"
python3 "$Q/oracle/evidence.py" 3
echo "Queue evidence $TMPDIR/evidence.json"
