#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export TMPDIR="$CARGO_TARGET_DIR/weblower" CARGO_PROFILE_RELEASE_LTO=false
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_NET_OFFLINE=true
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
export TMPDIR="$(cd "$TMPDIR" && pwd -P)"
export PATH="$PATH:$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n "s/^host: //p")/bin/gcc-ld"
linker=wasm-ld-$(clang -dumpversion | cut -d. -f1)
if ! command -v "$linker" >/dev/null; then
    printf '#!/usr/bin/env bash\nexec wasm-ld "$@"\n' > "$TMPDIR/$linker"
    chmod +x "$TMPDIR/$linker"
    export PATH="$PATH:$TMPDIR"
fi
if [[ ${1:-} == parity ]]; then
    exec python3 -B oracle/parity.py
fi
if [[ ${1:-} == joined ]]; then
    exec python3 -B oracle/combined.py
fi
if [[ ${1:-} == stock ]]; then
    shift
    exec python3 -B oracle/stock.py "$@"
fi
if [[ ${1:-} == mutations ]]; then
    shift
    exec python3 -B oracle/mutate.py "$@"
fi
exec python3 -B oracle/check.py "$@"
