# The native production writer as the dependent that reaches the native
# reader (audit finding 4): exact-store-file-host's own tests, unmodified,
# with every public reader body routed to K as in run.sh.
set -euo pipefail
here="$PWD"
lib=${1:-full}
mkdir -p "$S"
export TMPDIR="$S" CARGO_PROFILE_RELEASE_LTO=false
export W="$S/host-$lib"
rm -rf "$W"; mkdir -p "$W"; cd "$W"
cp -R "$RUST_TREE"/store/* .
members=$(for d in */; do [[ -f $d/Cargo.toml ]] && printf '"%s",' "${d%/}"; done)
printf '[workspace]\nresolver="2"\nmembers=[%s"kchecks"]\n' "$members" >Cargo.toml
sed -n '/^\[workspace.package\]/,/^$/p; /^\[profile.release\]/,/^$/p' "$RUST_TREE/Cargo.toml" >>Cargo.toml
mkdir -p kchecks/src
cp "$S/$lib/$lib.rs" kchecks/src/lib.rs
printf '[package]\nname="kchecks"\nversion="0.1.0"\nedition="2021"\n' >kchecks/Cargo.toml
printf 'fn main(){println!("cargo:rerun-if-changed=%s/lib%s.a");println!("cargo:rustc-link-search=native=%s");println!("cargo:rustc-link-lib=static=%s");}\n' "$S" "$lib" "$S" "$lib" > kchecks/build.rs
awk '{print} /^\[dependencies\]/ {print "kchecks={path=\"../kchecks\"}"}' reader/Cargo.toml >reader/Cargo.toml.new
mv reader/Cargo.toml.new reader/Cargo.toml
cp "$here/oracle/adapter/read.rs" reader/src/adapter.rs
python3 "$here/oracle/adapter/route.py" "$lib"
echo 'mod adapter;' >>reader/src/lib.rs
cp "$RUST_TREE/Cargo.lock" . 2>/dev/null || true
cargo generate-lockfile --offline
cargo test --target-dir "$S/target-host-$lib" --offline --locked --release -p exact-store-file-host ${HOST_TESTS:---lib} -- --test-threads=2
