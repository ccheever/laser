#!/usr/bin/env bash
set -eu
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")/.."
source oracle/wasm-env.sh
export W="${W:-$CARGO_TARGET_DIR/at_catalogue_inputs}"
mkdir -p "$W"
export TMPDIR="$W"
export AT_CI_PROVIDER="$(cd .. && pwd)"
if [[ -z ${AT_SDKROOT:-} ]] && command -v xcrun >/dev/null; then
  export AT_SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
fi
for f in "$@"; do
  rm -f "$W/$f.tsv"
  seed=1
  case "$f" in archive|recipe) seed=7;; esac
  run='if test -n "${LANE_ROOT:-}"; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/mutate.py '"$f"
  kmutate "$f.lsrk" --root . --seed "$seed" --max 40 --jobs 2 --out "$W/$f.tsv" \
    --fast "$run --fast" --run "$run" || test -s "$W/$f.tsv"
done
