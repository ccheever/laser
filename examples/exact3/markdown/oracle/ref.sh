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
cargo test --offline --locked -p exact-markdown --release -- --test-threads=1
