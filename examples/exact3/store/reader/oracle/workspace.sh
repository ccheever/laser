set -euo pipefail
mkdir -p "$S"
export TMPDIR="$S"
export PATH="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld:$PATH"
export W="$S/$1"
mkdir -p "$W"
cd "$W"
cp -R "$RUST_TREE"/store/{files,api,reader,faults,web,web-host,conformance,memory} .
sed -i '/^\[target.*dev-dependencies/,$d' conformance/Cargo.toml
printf '[workspace]\nresolver="2"\nmembers=["files","api","reader","faults","web","conformance","memory"]\n' >Cargo.toml
sed -n '/^\[workspace.package\]/,/^$/p; /^\[profile.release\]/,/^$/p' "$RUST_TREE/Cargo.toml" >>Cargo.toml
cargo generate-lockfile --offline
