set -eu
export TMPDIR="$GR_WORK" GR_VECTORS="$GR_WORK/inputs.jsonl"
python3 oracle/prepare.py
: > "$GR_VECTORS"
: > "$GR_WORK/typed.jsonl"
cd "$RUST_TREE"
cargo test --offline --locked --release -p exact-grants
cargo test --offline --locked --release --manifest-path "$TMPDIR/oracle/Cargo.toml" --lib -- --test-threads=1 --nocapture
