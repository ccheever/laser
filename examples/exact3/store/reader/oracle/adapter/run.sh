here="$PWD"
lib=${1:-full}
source oracle/workspace.sh "integrated-$lib"
mkdir -p kchecks/src
cp "$S/$lib/$lib.rs" kchecks/src/lib.rs
cat > kchecks/Cargo.toml <<'MANIFEST'
[package]
name="kchecks"
version="0.1.0"
edition="2021"
MANIFEST
printf 'fn main(){println!("cargo:rerun-if-changed=%s/lib%s.a");println!("cargo:rustc-link-search=native=%s");println!("cargo:rustc-link-lib=static=%s");}\n' "$S" "$lib" "$S" "$lib" > kchecks/build.rs
awk '{print} /^\[dependencies\]/ {print "kchecks={path=\"../kchecks\"}"}' reader/Cargo.toml >reader/Cargo.toml.new
mv reader/Cargo.toml.new reader/Cargo.toml
cp "$here/oracle/adapter/read.rs" reader/src/adapter.rs
python3 "$here/oracle/adapter/route.py" "$lib"
echo 'mod adapter;' >>reader/src/lib.rs
cargo generate-lockfile --offline
cargo test --target-dir "$S/target-$lib" --offline --locked --release -p exact-store-reader -p exact-store-web -- --test-threads=2
