source "${LANE_ROOT:-/home/ccheever/k-port/lanes/store-reader}/lane-env.sh"
here="$PWD"
source oracle/workspace.sh integrated
mkdir -p kchecks/src
cp "$S/rd/reader.rs" kchecks/src/lib.rs
cat > kchecks/Cargo.toml <<'MANIFEST'
[package]
name="kchecks"
version="0.1.0"
edition="2021"
MANIFEST
printf 'fn main(){println!("cargo:rustc-link-search=native=%s");println!("cargo:rustc-link-lib=static=rd");}\n' "$S" > kchecks/build.rs
sed -i '/^\[dependencies\]/a kchecks={path="../kchecks"}' reader/Cargo.toml
cp "$here/oracle/adapter/read.rs" reader/src/adapter.rs
sed -i 's/^    read_seeded(files, Seed::Sound)$/    adapter::read(files)/' reader/src/lib.rs
echo 'mod adapter;' >>reader/src/lib.rs
cargo generate-lockfile --offline
cargo test --offline --locked --release -p exact-store-reader -p exact-store-web -- --test-threads=2
