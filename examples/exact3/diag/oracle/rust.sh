source /Users/ccheever/k-port/lanes/small-a/lane-env.sh
set -eu
unset EXACT_BLESS
export TMPDIR="$LANE_ROOT/scratch"
crate=$(basename "$(dirname "$(pwd)")")
dst="$TMPDIR/ref-$crate"
mkdir -p "$dst"
cp -R "$LANE_ROOT/rust/$crate" "$dst/"
cd "$dst"
printf '[workspace]\nresolver="2"\nmembers=["%s"]\n' "$crate" > Cargo.toml
sed -n '/^\[workspace.package\]/,/^$/p; /^\[profile.release\]/,/^$/p' "$LANE_ROOT/rust/Cargo.toml" >> Cargo.toml
cp "$LANE_ROOT/rust/Cargo.lock" .
# Prune unrelated workspace entries before locked builds. Check the registry pins.
cargo metadata --offline --format-version 1 > metadata.json
python3 - <<'PY'
import os, json, pathlib
lock=(pathlib.Path(os.environ['LANE_ROOT'])/'rust/Cargo.lock').read_text()
for p in json.load(open('metadata.json'))['packages']:
    assert f"""name = "{p['name']}"
version = "{p['version']}" """ .strip() in lock,p
PY
cargo test --offline --locked --release
cargo build --offline --locked --release
