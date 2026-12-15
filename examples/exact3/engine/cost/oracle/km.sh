#!/usr/bin/env bash
set -eo pipefail
if [[ -n "$LANE_ROOT" && -f "$LANE_ROOT/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/ec-faults"
mkdir -p "$TMPDIR"
if [[ $(uname) == Darwin ]]; then
    sdk=com.apple.pkg.CLTools_SDK_macOS_LMOS
    root=$(pkgutil --pkg-info "$sdk" | awk '/^location:/ {print $2}') || root=
    rel=$(pkgutil --files "$sdk" | awk '/SDKs\/MacOSX26[.0-9]*\.sdk$/ && !seen++ {print}') || rel=
    if [[ -n $rel && -d "${root%/}/$rel" ]]; then export SDKROOT="${root%/}/$rel"; fi
fi
for f in "$@"; do
    code=0
    report="$TMPDIR/$f.tsv"
    : > "$report"
    kmutate "$f" --jobs "${EC_JOBS:-2}" --root "$PWD" --run 'if [ -n "$LANE_ROOT" ]; then source "$LANE_ROOT/lane-env.sh"; fi; python3 oracle/faults.py '"$f" --out "$report" || code=$?
    if (( code != 0 )); then
        [[ $code == 1 ]] && grep -q $'\tSURVIVED\t' "$report" || exit "$code"
    fi
done
python3 oracle/ledger.py "$@"
