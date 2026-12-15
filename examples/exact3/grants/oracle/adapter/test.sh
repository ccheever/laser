set -eu
here="$PWD/oracle/adapter"
python3 oracle/adapter/stage.py
cd "$RUST_TREE"
cargo metadata --format-version 1 --offline --locked --manifest-path "$GR_WORK/oracle/Cargo.toml" > "$GR_WORK/metadata.json"
python3 - <<'PYDATA'
from pathlib import Path
import hashlib,json,os,shutil
work=Path(os.environ["GR_WORK"])
packages=json.loads((work/"metadata.json").read_text())["packages"]
[url]=[p for p in packages if p["name"]=="url" and p["version"]=="2.5.9"]
source=Path(url["manifest_path"]).parent/"tests/urltestdata.json"
assert hashlib.sha256(source.read_bytes()).hexdigest()=="d2eef2efe1d230f86456b2910ddf268d755dcec4ee491efc1ecd7cf742d1499e"
shutil.copy(source,work/"urltestdata.json")
PYDATA
# Test the unmodified dependent on this host before linking the adapter.
cargo test --offline --locked --release -p exact-secrets > "$GR_WORK/reference-secrets.log" 2>&1 || {
    cat "$GR_WORK/reference-secrets.log"
    exit 1
}
export GR_ORIGINS="$GR_WORK/origins.k"
export CARGO_ENCODED_RUSTFLAGS="-Clink-arg=$GR_WORK/grants.o"
cargo test --offline --locked --release --manifest-path "$GR_WORK/integration/Cargo.toml" --workspace
python3 "$here/ownership.py"
cargo run --offline --locked --release --manifest-path "$GR_WORK/integration/grants/Cargo.toml" --example typed
cargo run --offline --locked --release --manifest-path "$GR_WORK/integration/grants/Cargo.toml" --example public > "$GR_WORK/public.k"
cargo test --offline --locked --release --manifest-path "$GR_WORK/oracle/Cargo.toml" --test boundaries
unset CARGO_ENCODED_RUSTFLAGS
export GR_ORIGINS="$GR_WORK/origins.rust"
cargo run --offline --locked --release --manifest-path "$GR_WORK/oracle/Cargo.toml" --example public > "$GR_WORK/public.rust"
cmp "$GR_WORK/public.rust" "$GR_WORK/public.k"
echo "$(wc -l < "$GR_WORK/public.k" | tr -d ' ') public policy results matched"
cmp "$GR_WORK/origins.rust" "$GR_WORK/origins.k"
echo "$(wc -l < "$GR_WORK/origins.k" | tr -d ' ') URL results matched"
python3 "$here/generated.py"
