set -euo pipefail
mkdir -p "$S"
export TMPDIR="$S"
export CARGO_PROFILE_RELEASE_LTO=false
gcc_ld="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld"
if [[ -d "$gcc_ld" ]]; then export PATH="$gcc_ld:$PATH"; fi
export W="$S/$1"
mkdir -p "$W"
cd "$W"
cp -R "$RUST_TREE"/store/{files,api,reader,faults,web,web-host,conformance,memory} .
sed '/^\[target.*dev-dependencies/,$d' conformance/Cargo.toml >conformance/Cargo.new
mv conformance/Cargo.new conformance/Cargo.toml
printf '[workspace]\nresolver="2"\nmembers=["files","api","reader","faults","web","conformance","memory"]\n' >Cargo.toml
sed -n '/^\[workspace.package\]/,/^$/p; /^\[profile.release\]/,/^$/p' "$RUST_TREE/Cargo.toml" >>Cargo.toml
cargo generate-lockfile --offline
