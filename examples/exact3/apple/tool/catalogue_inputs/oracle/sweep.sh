#!/usr/bin/env bash
set -eu
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")/.."
export W="${W:-$CARGO_TARGET_DIR/at_catalogue_inputs}"
mkdir -p "$W"
export TMPDIR="$W"
export AT_CI_PROVIDER="$(cd .. && pwd)"
if [[ -z ${AT_SDKROOT:-} ]] && command -v xcrun >/dev/null; then
  export AT_SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
fi
for f in "$@"; do
  rm -f "$W/$f.tsv"
  count=4
  seed=1
  case "$f" in archive|recipe) count=40; seed=7;; esac
  kmutate "$f.lsrk" --root . --seed "$seed" --max "$count" --out "$W/$f.tsv" \
    --run 'if test -n "${LANE_ROOT:-}"; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/mutate.py '"$f" || test -s "$W/$f.tsv"
done
