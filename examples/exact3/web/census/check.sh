#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export TMPDIR="${WEB_CENSUS_WORK:-$CARGO_TARGET_DIR/census}/tmp"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_NET_OFFLINE=true RUST_TEST_THREADS=2 CARGO_PROFILE_RELEASE_LTO=false
# Older LLVM linkers cannot parse SDK 27's arm64e.x1 TAPI entries.
# Respect an explicit SDK. Locate a compatible installed sibling via xcrun.
if [[ $(uname -s) == Darwin && -z ${SDKROOT:-} ]]; then
    sdk=$(xcrun --sdk macosx --show-sdk-path)
    for candidate in "$(dirname "$sdk")"/MacOSX26*.sdk; do
        if [[ -f "$candidate/usr/lib/libSystem.tbd" ]]; then
            export SDKROOT="$candidate"
            break
        fi
    done
fi
# Resolve version-manager shims so a timed-out Wasm execution is the
# process killed by the harness, with no surviving grandchild.
export PATH="$(dirname "$(node -p process.execPath)"):$PATH"
if ! command -v wasm-ld >/dev/null; then
    host=$(rustc -vV | sed -n "s/^host: //p")
    linker="$(rustc --print sysroot)/lib/rustlib/$host/bin/rust-lld"
    for name in wasm-ld wasm-ld-$(clang -dumpversion | cut -d. -f1); do
        ln -sf "$linker" "$TMPDIR/$name"
    done
    export PATH="$TMPDIR:$PATH"
fi
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
case ${1:-} in
    controls) exec python3 -B oracle/controls.py ;;
    timing) exec python3 -B oracle/timing.py ;;
    editor) exec python3 -B oracle/editor.py ;;
    bake) exec python3 -B oracle/assigned.py ;;
esac
if [[ ${1:-} == mutations ]]; then
    python3 -B oracle/audit.py
    exec python3 -B oracle/recheck.py
fi
python3 -B oracle/check.py "$@"
