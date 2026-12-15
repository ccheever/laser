set -euo pipefail
here="$PWD"
export W="$S/faults-$1"
export CARGO_TARGET_DIR="$S/target-$1"
mkdir -p "$W"
rm -f "$W/faults/tests/answers.rs"
cd "$W"
cp -R "$RUST_TREE"/store/{files,api,reader,faults,web,web-host,conformance,memory} .
cp "$here/oracle/explore_extra.rs" faults/tests/
sed '/^\[target.*dev-dependencies/,$d' conformance/Cargo.toml >conformance/Cargo.new
mv conformance/Cargo.new conformance/Cargo.toml
printf '[workspace]\nresolver="2"\nmembers=["files","api","reader","faults","web","conformance","memory"]\n' >Cargo.toml
sed -n '/^\[workspace.package\]/,/^$/p; /^\[profile.release\]/,/^$/p' "$RUST_TREE/Cargo.toml" >>Cargo.toml
mkdir -p kcuts/src
klib=${KLIB:-cut}
cp "$S/$klib/$klib.rs" kcuts/src/lib.rs
printf '[package]\nname="kcuts"\nversion="0.1.0"\nedition="2021"\n' >kcuts/Cargo.toml
printf 'fn main(){println!("cargo:rerun-if-changed=%s/lib%s.a");println!("cargo:rustc-link-search=native=%s");println!("cargo:rustc-link-lib=static=%s");}\n' "$S" "$klib" "$S" "$klib" >kcuts/build.rs
awk '{print} /^\[dependencies\]/ {print "kcuts={path=\"../kcuts\"}"}' faults/Cargo.toml >faults/Cargo.toml.new
mv faults/Cargo.toml.new faults/Cargo.toml
python3 -B "$here/oracle/adapter/route.py" "$here/oracle"
cargo generate-lockfile --offline
