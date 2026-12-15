set -eu
d="$JV_OUT"
export TMPDIR="$d"
bash oracle/adapter/build.sh
python3 oracle/adapter/install.py
bash oracle/link.sh adapter
bash oracle/link.sh grammar
if ! "$d/run_grammar" 1000000 > "$d/grammar.json" 2> "$d/scaling.log"; then
    cat "$d/scaling.log" >&2
    exit 1
fi
here=$PWD
cd "$d/adapter-src"
export CARGO_TARGET_DIR="$d/integration-target"
export CARGO_ENCODED_RUSTFLAGS="-Lnative=$d/adapter-build"$'\x1f'"-lstatic=jv"
export CARGO_ENCODED_RUSTDOCFLAGS="-Lnative=$d/adapter-build"
cargo test --release --offline --locked --no-fail-fast -p exact-js-value -p exact-core-fetch
cd "$here"
bash oracle/adapter/ibex.sh > "$d/ibex.log" 2>&1
