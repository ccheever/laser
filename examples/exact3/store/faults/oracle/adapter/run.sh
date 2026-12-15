source "$LANE_ROOT/lane-env.sh"
set -euo pipefail
here="$PWD"
export W="$S/faults-integrated"
mkdir -p "$W"
cd "$W"
cp -R "$LANE_ROOT"/rust/store/{files,api,reader,faults,web,web-host,conformance,memory} .
sed -i '/^\[target.*dev-dependencies/,$d' conformance/Cargo.toml
printf '[workspace]\nresolver="2"\nmembers=["files","api","reader","faults","web","conformance","memory"]\n' >Cargo.toml
sed -n '/^\[workspace.package\]/,/^$/p; /^\[profile.release\]/,/^$/p' "$LANE_ROOT/rust/Cargo.toml" >>Cargo.toml
mkdir -p kcuts/src
cp "$S/cut/cut.rs" kcuts/src/lib.rs
printf '[package]\nname="kcuts"\nversion="0.1.0"\nedition="2021"\n' >kcuts/Cargo.toml
printf 'fn main(){println!("cargo:rustc-link-search=native=%s");println!("cargo:rustc-link-lib=static=cut");}\n' "$S" >kcuts/build.rs
sed -i '/^\[dependencies\]/a kcuts={path="../kcuts"}' faults/Cargo.toml
python3 -B "$here/oracle/adapter/route.py" "$here/oracle"
cargo generate-lockfile --offline
cargo test --offline --locked --release -p exact-store-faults -p exact-store-reader -- --test-threads=2
