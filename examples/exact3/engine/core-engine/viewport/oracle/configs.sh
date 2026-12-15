#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -eu
# Additional type checks on the scratch adapter left by check.sh.
export TMPDIR="$CARGO_TARGET_DIR/ce-viewport" CARGO_PROFILE_DEV_DEBUG=0
export VIEWPORT_ABI="$TMPDIR/verify/abi"
cd "${VIEWPORT_CHECK_TREE:-$TMPDIR/verify/tree}"
for flags in '--cfg exact_native --cfg exact_typography --cfg exact_tier2_text --cfg exact_host_appkit' '--cfg exact_core_no_std'; do
    echo "$flags"
    RUSTFLAGS="$flags" cargo check --offline --locked --target-dir "$TMPDIR/configs/target" -p exact-core-engine --lib
done
