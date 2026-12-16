#!/bin/bash
set -euo pipefail
export VIEWS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$LASER_CACHE_DIR" "$CARGO_TARGET_DIR"
export CARGO_TARGET_DIR="$(realpath "$CARGO_TARGET_DIR")" LASER_CACHE_DIR="$(realpath "$LASER_CACHE_DIR")"
export TMPDIR="$(mktemp -d "$CARGO_TARGET_DIR/views.XXXXXXXX")" PYTHONDONTWRITEBYTECODE=1
echo "$TMPDIR"
(cd "$TMPDIR" && python3 "$VIEWS/oracle/toolchain.py" start)
if [[ ${1:-check} != build ]]; then
    export RUST_TREE="$(realpath "${RUST_TREE:?}")"
    source "$VIEWS/oracle/bun.sh"
fi
cd "$VIEWS"
parts=()
while IFS= read -r part; do parts+=("$part"); done < join
{ source oracle/prelude.sh; cat "${parts[@]}"; } > "$TMPDIR/views.lsrk"
cd "$TMPDIR"
for target in native64 wasm32; do
    "$LASER" verify views.lsrk --lean --target="$target" --json > "$target.json"
done
"$LASER" build views.lsrk --lean --release --target=native64 --emit-abi abi --static-lib libviews.a > build.log
"$LASER" build views.lsrk --lean --release --target=wasm32 -o views.wasm
python3 "$VIEWS/oracle/owners.py"
python3 "$VIEWS/oracle/toolchain.py" verify
if [[ ${1:-check} == build ]]; then exit; fi
export CARGO_PROFILE_RELEASE_LTO=false
python3 "$VIEWS/oracle/lens_wasm.py" | tee lens-wasm.log
python3 "$VIEWS/oracle/workspace.py"
python3 "$VIEWS/oracle/adapter/registered.py"
if [[ ${1:-check} == adapter ]]; then source "$VIEWS/oracle/adapter/test.sh"; exit; fi
cd "$VIEWS"
source oracle/harvest.sh
if [[ ${1:-check} == record ]]; then echo "Recorded $TMPDIR/vectors"; exit; fi
cmp vectors "$VIEWS/oracle/vectors"
source "$VIEWS/oracle/parity.sh"
source "$VIEWS/oracle/modules.sh"
(source "$VIEWS/oracle/graph.sh" layer snapshot scene directory pending reading)
(source "$VIEWS/oracle/providers.sh")
source "$VIEWS/oracle/bytes.sh"
if [[ ${1:-check} == replay ]]; then exit; fi
(source "$VIEWS/oracle/adapter/test.sh")
python3 "$VIEWS/oracle/evidence.py"
echo "Evidence written to $TMPDIR/evidence.json"
