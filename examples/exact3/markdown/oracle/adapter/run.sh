set -euo pipefail
export CARGO_TARGET_DIR="$D/integrated-target" CARGO_PROFILE_TEST_DEBUG=0
export OVERLAY=$(mktemp -d "$D/integration.XXXXXX")
if [[ $(uname) = Darwin ]]; then
    cp -cR "$R" "$OVERLAY/tree"
else
    cp -a "$R" "$OVERLAY/tree"
fi
export OVERLAY="$OVERLAY/tree"
clang -O3 -ffp-contract=off -c "$D/k/md.c" -o "$D/k/md.o"
ar rcs "$D/k/libmd.a" "$D/k/md.o"
python3 oracle/adapter/install.py
cd "$OVERLAY"
cargo test --offline --locked -p exact-markdown -j 2 -- --test-threads=1 --include-ignored
cargo test --offline --locked -p llp-terminal -j 2 -- --test-threads=1
