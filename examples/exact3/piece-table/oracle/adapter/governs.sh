source /Users/ccheever/k-port/lanes/small-a/lane-env.sh
source oracle/env.sh
export PORT_DIR="$PWD" BINDINGS="$s/abi/port.rs"
ref="$LANE_ROOT/rust"
dir=$(mktemp -d "$s/workspace.XXXXXX")
echo "$dir" > "$s/workspace.path"
cp -cR "$ref/." "$dir"
if [ "${1:-}" != stock ]; then
cp oracle/adapter/lib.rs "$dir/piece-table/src/lib.rs"
sed -n '/^#\[cfg(test)\]/,$p' "$ref/piece-table/src/source.rs" >> "$dir/piece-table/src/lib.rs"
fi
cd "$dir"
printf '[workspace]\nresolver="2"\nmembers=["piece-table","cli/governs","cli/op","diag"]\n' > Cargo.toml
sed -n '/^\[workspace.package\]/,/^$/p' "$ref/Cargo.toml" >> Cargo.toml
export RUSTFLAGS="-L native=$s -l static=port"
cargo metadata --offline --format-version 1 > "$s/adapter-meta.json"
cargo test --offline --locked --no-run --message-format=json -p exact-piece-table -p exact-governs > "$s/adapter.jsonl"
# The dependent inspects the repository including its workspace and source budgets.
# Restore the original inputs after linking the K-backed test executables.
cp "$ref"/Cargo.{toml,lock} .
cp "$ref/piece-table/src/lib.rs" piece-table/src/
git init -q
git add -f .
python3 - "$s/adapter.jsonl" <<'PY'
import json,sys,subprocess
bins=[m["executable"] for m in map(json.loads,open(sys.argv[1])) if m.get("executable") and m["profile"]["test"]]
assert len(bins)==5,bins
failed=0
for exe in bins:
 print(exe,flush=True)
 rc=subprocess.run([exe,"--test-threads=2"]).returncode
 if rc: failed+=1
sys.exit(failed)
PY
