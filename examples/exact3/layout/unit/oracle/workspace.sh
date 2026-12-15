set -eu
d="$OUT_DIR"
export CARGO_TARGET_DIR="$d/workspace-target"
mkdir -p "$d/workspace"
cd "$d/workspace"
for dir in layout/{unit,api,block,columns,grid,flex,shapes} text/{engine,balance,tables}; do
    mkdir -p "${dir%/*}"
    cp -R "$RUST_TREE/$dir" "$dir"
done
cat >Cargo.toml <<'END'
[workspace]
members = ["layout/unit","layout/api","layout/block","layout/columns","layout/grid","layout/flex","layout/shapes","text/engine","text/balance","text/tables"]
resolver = "2"
[workspace.package]
edition = "2021"
version = "0.1.0"
license = "MIT"
END
cp "$RUST_TREE/Cargo.lock" Cargo.lock
# Reconcile only the lockfile's workspace membership, offline.
cargo metadata --offline --format-version 1 >"$d/metadata.json"
python3 - "$RUST_TREE/Cargo.lock" <<'PY'
import json,sys
lock=open(sys.argv[1]).read()
for p in json.load(open('../metadata.json'))['packages']:
    assert f'name = "{p["name"]}"\nversion = "{p["version"]}"' in lock,p["name"]
PY
# Preserve the manifest inventory read by uncovered(), outside the reduced workspace.
for manifest in "$RUST_TREE"/{layout,text}/*/Cargo.toml; do
    relative=${manifest#"$RUST_TREE/"}
    if ! test -e "$relative"; then
        mkdir -p "${relative%/*}"
        cp "$manifest" "$relative"
    fi
done
cargo test --release --locked --offline -p exact-layout-unit --test unit_throughout -- --ignored --test-threads=1 --nocapture >"$d/hourly.log" 2>&1
