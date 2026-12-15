set -eu
bash oracle/build.sh >"$S/bench-faults-build.log"
rustc --edition 2021 -O -C panic=abort @"$S/rust-link.args" -L "$S" -lstatic=faults oracle/bench.rs -o "$S/fbench"
"$S/fbench"
