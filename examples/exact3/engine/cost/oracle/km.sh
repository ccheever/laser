#!/usr/bin/env bash
set -eo pipefail
cd -P "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/ec-faults"
mkdir -p "$TMPDIR"
# An independent invocation needs a fresh rendering, even if the last
# full check used a different crate, test set or target directory.
export PYTHONDONTWRITEBYTECODE=1 EC_DIR="$TMPDIR/input"
mkdir -p "$EC_DIR"
grep -hv '^from ' $(cat modules) > "$EC_DIR/cost.lsrk"
python3 oracle/replay.py
if [[ $(uname) == Darwin ]]; then
    sdk=com.apple.pkg.CLTools_SDK_macOS_LMOS
    root=$(pkgutil --pkg-info "$sdk" | awk '/^location:/ {print $2}') || root=
    rel=$(pkgutil --files "$sdk" | awk '/SDKs\/MacOSX26[.0-9]*\.sdk$/ && !seen++ {print}') || rel=
    if [[ -n $rel && -d "${root%/}/$rel" ]]; then export SDKROOT="${root%/}/$rel"; fi
fi
for f in "$@"; do
    code=0
    report="$TMPDIR/$f.tsv"
    if python3 oracle/sweeps.py reuse "$f"; then
        cp "oracle/sweeps/$f.tsv" "$report"
        continue
    fi
    python3 oracle/sweeps.py stamp "$f"
    export EC_ORIGINAL="$PWD/$f"
    : > "$report"
    kmutate "$f" --max 40 --jobs 2 --root "$(pwd -P)" \
        --fast "python3 oracle/faults.py $f --fast" --run 'python3 oracle/faults.py '"$f" --out "$report" || code=$?
    if (( code != 0 )); then
        [[ $code == 1 ]] && grep -q $'\tSURVIVED\t' "$report" || exit "$code"
    fi
done
python3 oracle/ledger.py "$@"
