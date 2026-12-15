source /home/ccheever/k-port/lanes/js-value/lane-env.sh
set -eu
d="$LANE_ROOT/scratch"
export TMPDIR="$d"
bash oracle/adapter/build.sh
python3 oracle/adapter/install.py
bash oracle/link.sh adapter
cd "$d/integrated"
export CARGO_TARGET_DIR="$d/integration-target"
export RUSTFLAGS="-Lnative=$d/adapter-build -lstatic=jv"
export RUSTDOCFLAGS="-Lnative=$d/adapter-build"
cargo test --release --offline --locked --no-fail-fast -p exact-js-value -p exact-core-fetch
