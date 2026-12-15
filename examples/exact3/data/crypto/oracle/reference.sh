source /Users/ccheever/k-port/lanes/crypto/lane-env.sh
source "$LANE_ROOT/laser/examples/exact3/data/crypto/oracle/env.sh"
mkdir -p "$s/ref/data"
cd "$s/ref"
for path in trust data/crypto; do
  mkdir -p "$path"
  cp -R "$LANE_ROOT/rust/$path/" "$path/"
done
printf '[workspace]\nmembers = ["trust","data/crypto"]\nresolver = "2"\n' >Cargo.toml
sed -n '/^\[workspace.package\]/,+3p; /^\[profile.release\]/,+5p' "$LANE_ROOT/rust/Cargo.toml" >>Cargo.toml
cp "$LANE_ROOT/rust/Cargo.lock" .
# Drop unrelated workspace packages without building anything.
cargo tree --offline >"$s/tree.log"
python3 - "$LANE_ROOT/rust/Cargo.lock" <<'PY'
import re, sys
def pins(f):
    return set(re.findall(r'name = "([^"]+)"\nversion = "(.*?)"(?:\nsource = "(.*?)"\nchecksum = "(.*?)")?',open(f).read()))
assert pins('Cargo.lock') <= pins(sys.argv[1])
PY
cargo test --release --offline --locked
cargo build --release --offline --locked
