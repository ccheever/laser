set -eu
oracle="$PWD/oracle"
export FS_WITNESS="$TMPDIR/entries.bin"
rm -f "$FS_WITNESS"
clang -std=c11 -O3 -ffp-contract=off -Dlaser_fs_api=actual_fs_api \
    -Dlaser_fs_step=actual_fs_step -Dlaser_fs_resident=actual_fs_resident \
    -Dlaser_fs_capacity=actual_fs_capacity -Dlaser_fs_terminal=actual_fs_terminal -Dlaser_fs_complete=actual_fs_complete \
    -Dlaser_fs_directory_bound=actual_fs_directory_bound \
    -c "$TMPDIR/build/fs.c" -o "$TMPDIR/fs.o"
clang -std=c11 -I "$TMPDIR/build" -c oracle/witness.c -o "$TMPDIR/witness.o"
ar rcs "$TMPDIR/libkfilesystem.a" "$TMPDIR/fs.o" "$TMPDIR/witness.o"
export API_RECORD="$TMPDIR/k-api.json"
rm -f "$API_RECORD"
dst="$TMPDIR/overlay/filesystem"
rm -f "$dst/examples/decoder.rs"
src="$RUST_TREE/filesystem/src"
cp oracle/adapter/{host,lib}.rs "$dst/src/"
sed -n '/^#\[cfg(test)\]/,$p' "$src/directory.rs" >> "$dst/src/lib.rs"
cp "$src/tests.rs" "$dst/src/"
cp oracle/adapter/tests.rs "$dst/src/testing.rs"
cp oracle/adapter/cli.rs "$dst/src/cli.rs"
cp oracle/challenge.rs "$dst/examples/"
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
"$CARGO_TARGET_DIR/debug/exact-filesystem" --serve-reads </dev/null
printf '[' | "$CARGO_TARGET_DIR/debug/exact-filesystem" 2>"$TMPDIR/error-k" || test "$?" = 1
printf '[' | "$TMPDIR/rust-filesystem" 2>"$TMPDIR/error-stock" || test "$?" = 1
cmp "$TMPDIR/error-stock" "$TMPDIR/error-k"
python3 "$oracle/witness.py"
