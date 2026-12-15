source /Users/ccheever/k-port/lanes/crypto/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/data/crypto"
source oracle/env.sh
src="$LANE_ROOT/rust/data/crypto/src/lib.rs"
{
  cat oracle/harvest.rs
  echo 'mod private {'
  sed -n '/^#\[derive(Clone, Debug)\]/,/^\/\/\/ A SHA-2 size/{ /^\/\/\/ A SHA-2 size/!p; }' "$src"
  echo 'pub fn keyed(k:[u8;32],n:[u8;12],c:u32)->AgentStream { AgentStream::keyed(k,n,c) } }'
  sed -n '/^mod tests/,$ { /#\[test\]/d; s/^    fn /    pub fn /; p; }' "$src"
} >"$s/harvest.rs"
rustc --edition=2021 -O -C lto=thin -C panic=abort -L dependency="$deps" --extern exact_data_crypto="$CARGO_TARGET_DIR/release/libexact_data_crypto.rlib" "$s/harvest.rs" -o "$s/record"
"$s/record" >"$s/crypto.vectors"
cmp oracle/vectors.txt "$s/crypto.vectors"
echo "$(wc -l <"$s/crypto.vectors" | tr -d " ") vector operations"
python3 oracle/replay.py <"$s/crypto.vectors" >"$s/replay.lsrk"
