#!/bin/sh
# Records the Rust crate's answers and checks the committed vectors against
# them, then writes the K replay of those vectors.
here=$(cd "$(dirname "$0")/.." && pwd -P)
shared="$here/oracle"
CHECK_CRATE=crypto
export CHECK_CRATE
. "$shared/env.sh"
cd "$here"
src="$RUST_TREE/data/crypto/src/lib.rs"
{
  cat oracle/harvest.rs
  echo 'mod private {'
  sed -n '/^#\[derive(Clone, Debug)\]/,/^\/\/\/ A SHA-2 size/{ /^\/\/\/ A SHA-2 size/!p; }' "$src"
  echo 'pub fn keyed(k:[u8;32],n:[u8;12],c:u32)->AgentStream { AgentStream::keyed(k,n,c) } }'
  sed -n '/^mod tests/,$ { /#\[test\]/d; s/^    fn /    pub fn /; p; }' "$src"
} >"$s/ref/harvest/main.rs"
oracle_cargo run -p exact3-k-harvest >"$s/crypto.vectors"
cmp oracle/vectors.txt "$s/crypto.vectors"
echo "$(wc -l <"$s/crypto.vectors" | tr -d " ") vector operations"
python3 oracle/replay.py <oracle/vectors.txt >"$s/replay.lsrk"
