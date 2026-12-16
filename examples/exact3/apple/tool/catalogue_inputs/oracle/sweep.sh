#!/usr/bin/env bash
set -eu
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")/.."
export W="${W:-$CARGO_TARGET_DIR/at_catalogue_inputs}"
mkdir -p "$W"
export TMPDIR="$W"
export AT_CI_PROVIDER="$(cd .. && pwd)"
if test -d /Library/Developer/CommandLineTools/SDKs/MacOSX26.sdk; then
  export AT_SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.sdk
fi
for f in "$@"; do
  rm -f "$W/$f.tsv"
  kmutate "$f.lsrk" --root . --max 4 --out "$W/$f.tsv" \
    --run 'if test -n "${LANE_ROOT:-}"; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/mutate.py '"$f" || test -s "$W/$f.tsv"
done
