if [ -n "${CHECK_ENV:-}" ]; then source "$CHECK_ENV"; fi
set -eu
unset EXACT_BLESS
export TMPDIR="$CARGO_TARGET_DIR/tmp"
mkdir -p "$TMPDIR"
crate=$(basename "$(dirname "$(pwd)")")
dst=$(mktemp -d "$TMPDIR/ref-$crate.XXXXXX")
printf '%s\n' "$dst" > "$TMPDIR/$crate/reference.path"
cp -R "$RUST_TREE/$crate" "$dst/"
cd "$dst"
printf '[workspace]\nresolver="2"\nmembers=["%s"]\n' "$crate" > Cargo.toml
sed -n '/^\[workspace.package\]/,/^$/p; /^\[profile.release\]/,/^$/p' "$RUST_TREE/Cargo.toml" >> Cargo.toml
cp "$RUST_TREE/Cargo.lock" .
# Prune unrelated workspace entries before locked builds. Check the registry pins.
cargo metadata --offline --format-version 1 > metadata.json
python3 - <<'PY'
import os, json, pathlib
lock=(pathlib.Path(os.environ['RUST_TREE'])/'Cargo.lock').read_text()
for p in json.load(open('metadata.json'))['packages']:
    assert f"""name = "{p['name']}"
version = "{p['version']}" """ .strip() in lock,p
PY
cargo test --offline --locked --release
cargo build --offline --locked --release --message-format=json > artifacts.json
