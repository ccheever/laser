#!/usr/bin/env bash
set -eu
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:+$LANE_ROOT/rust}}"
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_RELEASE_LTO=false
mkdir -p "$CARGO_TARGET_DIR/forma_view/tmp"
export TMPDIR="$CARGO_TARGET_DIR/forma_view/tmp"
cd "$(dirname "$0")"
python3 -B ../../../base/refresh.py vendor/base
python3 -B ../../../base/refresh.py relocation/vendor/base
cmp vendor/base/fields.lsrk relocation/vendor/base/fields.lsrk
for provider in foundation/bytes params/params params/text design/packages; do
    cmp "relocation/vendor/$provider.lsrk" "../../lower/$provider.lsrk"
done
case "${1:-check}" in
    check|--k-only|--vectors-only) python3 -B oracle/inject.py ;;
esac
exec python3 -u oracle/check.py "$@"
