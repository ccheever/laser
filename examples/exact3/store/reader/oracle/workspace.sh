source "${LANE_ROOT:-/home/ccheever/k-port/lanes/store-reader}/lane-env.sh"
set -euo pipefail
export S="$LANE_ROOT/scratch/reader-proof"
mkdir -p "$S"
export TMPDIR="$S"
export PATH="$(rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin/gcc-ld:$PATH"
export W="$S/$1"
mkdir -p "$W"
cd "$W"
cp -R "$LANE_ROOT"/rust/store/{files,api,reader,faults,web,web-host,conformance,memory} .
sed -i '/^\[target.*dev-dependencies/,$d' conformance/Cargo.toml
printf '[workspace]\nresolver="2"\nmembers=["files","api","reader","faults","web","conformance","memory"]\n' >Cargo.toml
sed -n '/^\[workspace.package\]/,/^$/p; /^\[profile.release\]/,/^$/p' "$LANE_ROOT/rust/Cargo.toml" >>Cargo.toml
cargo generate-lockfile --offline
