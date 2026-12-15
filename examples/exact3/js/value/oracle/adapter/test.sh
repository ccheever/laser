if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -eu
d="$JV_OUT"
export TMPDIR="$d"
bash oracle/adapter/build.sh
python3 oracle/adapter/install.py
bash oracle/link.sh adapter
here=$PWD
cd "$d/integrated"
export CARGO_TARGET_DIR="$d/integration-target"
export RUSTFLAGS="-Lnative=$d/adapter-build -lstatic=jv"
export RUSTDOCFLAGS="-Lnative=$d/adapter-build"
cargo test --release --offline --locked --no-fail-fast -p exact-js-value -p exact-core-fetch
cd "$here"
bash oracle/adapter/ibex.sh > "$d/ibex.log" 2>&1
