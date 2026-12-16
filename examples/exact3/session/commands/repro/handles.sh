#!/usr/bin/env bash
set -euo pipefail
if [[ -f "${LANE_ROOT:-}/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")/.."
work=$(mktemp -d "$CARGO_TARGET_DIR/ios-options.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
cp ../types.lsrk vendor/base/*.lsrk repro/handles.lsrk "$work/"
while read -r file; do cat "$file"; echo; done < sources.order | sed -e 's|"../types.lsrk"|"types.lsrk"|' -e 's|"vendor/base/|"|' > "$work/options.lsrk"
cd "$work"
"$LASER" test handles.lsrk --json
