set -eu
export API_RECORD="$TMPDIR/k-api.json"
dst="$TMPDIR/overlay/filesystem"
rm -f "$dst/examples/decoder.rs"
src="$RUST_TREE/filesystem/src"
cp oracle/adapter/{host,lib}.rs "$dst/src/"
sed -n '/^#\[cfg(test)\]/,$p' "$src/directory.rs" >> "$dst/src/lib.rs"
cp "$src/tests.rs" "$dst/src/"
cp oracle/adapter/tests.rs "$dst/src/testing.rs"
cp oracle/adapter/cli.rs "$dst/src/cli.rs"
cat > "$dst/src/main.rs" <<'RS'
#[cfg(test)]
include!("testing.rs");
#[cfg(not(test))]
include!("cli.rs");
RS
cmp "$src/tests.rs" "$dst/src/tests.rs"
cat > "$dst/build.rs" <<'RS'
fn main() {
    let dir = std::env::var("FS_BUILD_DIR").unwrap();
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rerun-if-changed={dir}/libkfilesystem.a");
    println!("cargo:rerun-if-changed={dir}/build/fs.rs");
}
RS
cd "$TMPDIR/overlay"
cargo test --offline --locked -p exact-filesystem -- --test-threads=2
cmp "$TMPDIR/stock-api.json" "$TMPDIR/k-api.json"
