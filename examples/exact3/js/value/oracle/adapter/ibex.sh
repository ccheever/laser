if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -eu
d="$JV_OUT"
cd "$d/integrated"
export CARGO_TARGET_DIR="$d/ibex-target"
export RUSTFLAGS="-Lnative=$d/adapter-build -lstatic=jv"
export CARGO_PROFILE_TEST_DEBUG=0
cargo test --offline --locked -p exact-js-ibex --test ota_fuzz_and_profiles \
    ibex_seam_typed_slab_parity_matches_exact_js_value_utf8_and_utf16 -- --exact
