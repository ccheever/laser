set -euo pipefail
d="$D/ref"
mkdir -p "$d/markdown"
cd "$d"
for file in README.md AGENTS.md rules llp markdown/src markdown/tests; do
    if [[ -L "$file" ]]; then unlink "$file"; fi
    ln -s "$R/$file" "$file"
done
cat > Cargo.toml <<'TOML'
[workspace]
members=["markdown"]
resolver="2"
[workspace.package]
edition="2021"
version="0.1.0"
license="MIT"
TOML
cp "$R/markdown/Cargo.toml" markdown/
cargo generate-lockfile --offline
cargo build --offline --locked -p exact-markdown --lib --release --message-format=json > "$D/artifacts.jsonl"
python3 - "$D" <<'PYTHON'
import json, pathlib, sys
root=pathlib.Path(sys.argv[1])
artifacts=map(json.loads,(root/"artifacts.jsonl").read_text().splitlines())
lib,=[f for item in artifacts if item.get("reason")=="compiler-artifact"
      and item["target"]["name"]=="exact_markdown" for f in item["filenames"] if f.endswith(".rlib")]
if not pathlib.Path(lib).is_file(): raise SystemExit("missing reference artifact")
(root/"rlib").write_text(lib)
PYTHON
cargo test --offline --locked -p exact-markdown --release -- --test-threads=1
