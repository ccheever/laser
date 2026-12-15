source "$LANE_ROOT/lane-env.sh"
set -eu
export S="$LANE_ROOT/scratch"
export TMPDIR="$S"
here="$PWD"
cd "$S/reference"
mkdir -p kchecks/src
cp "$S/rd/reader.rs" kchecks/src/lib.rs
cat > kchecks/Cargo.toml <<'MANIFEST'
[package]
name="kchecks"
version="0.1.0"
edition="2021"
MANIFEST
printf 'fn main(){println!("cargo:rustc-link-search=native=%s");println!("cargo:rustc-link-lib=static=rd");}\n' "$S" > kchecks/build.rs
cp "$LANE_ROOT/rust/store/reader/Cargo.toml" reader/Cargo.toml
echo 'kchecks={path="../kchecks"}' >>reader/Cargo.toml
cp -R "$LANE_ROOT/rust/store/reader/src" reader/
cp "$here/oracle/check.rs" reader/src/kcheck.rs
printf '\n#[cfg(test)]\nmod kcheck;\n' >>reader/src/lib.rs
# Only change the test import. The wrapper calls the original read on every image.
sed -i 's/{read, read_seeded,/{kcheck::read, read_seeded,/' reader/src/compare_tests.rs reader/src/tests.rs
cargo generate-lockfile --offline
cargo test --offline --locked --release -p exact-store-reader -- "$@" --test-threads=2
