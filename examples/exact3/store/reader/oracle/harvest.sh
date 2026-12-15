here="$PWD"
source oracle/workspace.sh harvest
export VECTORS="$W/reader.bin"
export CHAIN="$W/chain.bin" PARTS="$W/parts.txt"
export IMAGES="$W/images.bin"
cat "$here/oracle/chain.rs" "$here/oracle/images.rs" >>reader/src/native_chain_tests.rs
cat "$here/oracle/parts.rs" >>reader/src/native_part_tests.rs
cp "$here/oracle/harvest.rs" reader/src/kcheck.rs
printf '\n#[cfg(test)]\nmod kcheck;\n' >>reader/src/lib.rs
for file in reader/src/compare_tests.rs reader/src/tests.rs; do
    sed 's/{read, read_seeded,/{kcheck::read, read_seeded,/' "$file" >"$file.new"
    mv "$file.new" "$file"
done
cargo build --offline --locked --release -p exact-store-reader --message-format=json >"$S/reader-build.json"
python3 "$here/oracle/linkargs.py" "$S/reader-build.json" "$S/rust-link.args" exact_store_reader
cargo test --offline --locked --release -p exact-store-reader -- --test-threads=1
