set -euo pipefail
here="$PWD"
export W="$S/faults-$1"
export CARGO_TARGET_DIR="$S/target-$1"
mkdir -p "$W"
rm -f "$W/faults/tests/answers.rs"
cd "$W"
cp -R "$RUST_TREE"/store/{files,api,reader,faults,web,web-host,conformance,memory} .
sed -i '/^\[target.*dev-dependencies/,$d' conformance/Cargo.toml
printf '[workspace]\nresolver="2"\nmembers=["files","api","reader","faults","web","conformance","memory"]\n' >Cargo.toml
sed -n '/^\[workspace.package\]/,/^$/p; /^\[profile.release\]/,/^$/p' "$RUST_TREE/Cargo.toml" >>Cargo.toml
mkdir -p kcuts/src
cp "$S/cut/cut.rs" kcuts/src/lib.rs
printf '[package]\nname="kcuts"\nversion="0.1.0"\nedition="2021"\n' >kcuts/Cargo.toml
printf 'fn main(){println!("cargo:rerun-if-changed=%s/libcut.a");println!("cargo:rustc-link-search=native=%s");println!("cargo:rustc-link-lib=static=cut");}\n' "$S" "$S" >kcuts/build.rs
sed -i '/^\[dependencies\]/a kcuts={path="../kcuts"}' faults/Cargo.toml
python3 -B "$here/oracle/adapter/route.py" "$here/oracle"
cargo generate-lockfile --offline
