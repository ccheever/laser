set -eu
source /Users/ccheever/k-port/lanes/markdown/lane-env.sh
export D="$LANE_ROOT/scratch" R="$LANE_ROOT/rust" TMPDIR="$LANE_ROOT/scratch"
if [[ -d "$D/cargo/git/checkouts" ]]; then
    export CARGO_HOME="$D/cargo"
fi
export CARGO_TARGET_DIR="$D/integrated-target" CARGO_PROFILE_TEST_DEBUG=0
test -d "$D/integration" || cp -cR "$R" "$D/integration"
clang -O3 -ffp-contract=off -c "$D/k/md.c" -o "$D/k/md.o"
ar rcs "$D/k/libmd.a" "$D/k/md.o"
python3 oracle/audit.py
python3 oracle/adapter/install.py
cd "$D/integration"
cargo test --offline --locked -p exact-markdown -j 2 -- --test-threads=1 --include-ignored
cargo test --offline --locked -p llp-terminal -j 2 -- --test-threads=1
