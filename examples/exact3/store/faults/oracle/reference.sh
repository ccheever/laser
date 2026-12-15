source "$LANE_ROOT/lane-env.sh"
export TMPDIR="$LANE_ROOT/scratch"
set -eu
cd "$LANE_ROOT/scratch"
mkdir -p reference
cd reference
cp -R "$LANE_ROOT"/rust/store/{files,api,reader,faults,web,web-host} .
sed -i '/^\[dev-dependencies\]/,$d' web/Cargo.toml
printf '[workspace]\nresolver="2"\nmembers=["files","api","reader","faults","web"]\n' >Cargo.toml
sed -n '/^\[workspace.package\]/,/^$/p; /^\[profile.release\]/,/^$/p' "$LANE_ROOT/rust/Cargo.toml" >>Cargo.toml
cargo generate-lockfile --offline
cargo test --release --locked --offline -p exact-store-reader -p exact-store-faults -- --test-threads=2
