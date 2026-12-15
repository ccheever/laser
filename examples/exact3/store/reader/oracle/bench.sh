set -eu
here="$PWD"
source oracle/workspace.sh reader-bench
cargo build --offline --locked --release -p exact-store-reader --message-format=json >"$S/reader-build.json"
python3 "$here/oracle/linkargs.py" "$S/reader-build.json" "$S/rust-link.args" exact_store_reader
cd "$here"
bash oracle/build.sh >"$S/bench-reader-build.log"
rustc --edition 2021 -O -C panic=abort @"$S/rust-link.args" -L "$S" -lstatic=rd oracle/bench.rs -o "$S/rbench"
"$S/rbench"
