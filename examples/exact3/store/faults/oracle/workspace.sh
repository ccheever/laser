source "${LANE_ROOT:-/home/ccheever/k-port/lanes/store-reader}/lane-env.sh"
set -euo pipefail
export S="$LANE_ROOT/scratch"
export TMPDIR="$S"
export PATH="$(rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin/gcc-ld:$PATH"
export W="$S/faults-oracle"
mkdir -p "$W"
rm -f "$W/faults/tests/recorded.rs"
cp -R "$LANE_ROOT"/rust/store/{files,faults} "$W/"
printf '[workspace]\nresolver="2"\nmembers=["files","faults"]\n' >"$W/Cargo.toml"
sed -n '/^\[workspace.package\]/,/^$/p; /^\[profile.release\]/,/^$/p' "$LANE_ROOT/rust/Cargo.toml" >>"$W/Cargo.toml"
cargo generate-lockfile --offline --manifest-path "$W/Cargo.toml"
cargo build --offline --locked --release --manifest-path "$W/Cargo.toml" -p exact-store-faults
