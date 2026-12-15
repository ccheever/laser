source "${LANE_ROOT:-/home/ccheever/k-port/lanes/store-reader}/lane-env.sh"
here="$PWD"
source oracle/workspace.sh harvest
export VECTORS="$W/reader.bin"
export CHAIN="$W/chain.bin" PARTS="$W/parts.txt"
cat "$here/oracle/chain.rs" >>reader/src/native_chain_tests.rs
cat "$here/oracle/parts.rs" >>reader/src/native_part_tests.rs
cp "$here/oracle/harvest.rs" reader/src/kcheck.rs
printf '\n#[cfg(test)]\nmod kcheck;\n' >>reader/src/lib.rs
sed -i 's/{read, read_seeded,/{kcheck::read, read_seeded,/' reader/src/compare_tests.rs reader/src/tests.rs
cargo test --offline --locked --release -p exact-store-reader -- --test-threads=1
