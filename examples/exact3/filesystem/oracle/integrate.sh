set -eu
source /home/ccheever/k-port/lanes/filesystem/lane-env.sh
export TMPDIR="$LANE_ROOT/scratch" CARGO_PROFILE_TEST_DEBUG=0
export API_RECORD="$TMPDIR/k-api.json"
cd "$LANE_ROOT/laser/examples/exact3/filesystem"
dst="$TMPDIR/overlay/filesystem"
src="$LANE_ROOT/rust/filesystem/src"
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
    let dir = std::env::var("LANE_ROOT").unwrap()+"/scratch";
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rerun-if-changed={dir}/libkfilesystem.a");
    println!("cargo:rerun-if-changed={dir}/build/fs.rs");
}
RS
cd "$TMPDIR/overlay"
cargo test --offline --locked -p exact-filesystem -- --test-threads=2
cmp "$TMPDIR/stock-api.json" "$TMPDIR/k-api.json"
