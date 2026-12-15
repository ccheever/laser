set -eu
source /Users/ccheever/k-port/lanes/markdown/lane-env.sh
d="$LANE_ROOT/scratch/ref"
export TMPDIR="$LANE_ROOT/scratch"
mkdir -p "$d/markdown"
cd "$d"
for file in README.md AGENTS.md rules llp markdown/src markdown/tests; do
    test -e "$file" || ln -s "$LANE_ROOT/rust/$file" "$file"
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
cp "$LANE_ROOT/rust/markdown/Cargo.toml" markdown/
cargo generate-lockfile --offline
cargo test --offline --locked -p exact-markdown --release -- --test-threads=1
