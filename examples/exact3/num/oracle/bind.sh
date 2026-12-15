source /Users/ccheever/k-port/lanes/num/lane-env.sh
set -euo pipefail
d="$LANE_ROOT/scratch"
export TMPDIR="$d"
cd "$LANE_ROOT/rust"
clang -std=c11 -O3 -ffp-contract=off -fstack-usage -c "$d/num.c" -o "$d/library.o"
llvm-ar rcsD "$d/libnumber.a" "$d/library.o"
rustc --edition 2024 -O --crate-name num_k --crate-type rlib "$d/num.rs" -Lnative="$d" -lstatic=number --out-dir "$d"
