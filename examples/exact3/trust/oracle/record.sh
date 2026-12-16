#!/bin/sh
# Harvests the inputs of the crate's own tests and of the added cases with
# the Rust answers, and checks the committed vectors against them.
here=$(cd "$(dirname "$0")/.." && pwd -P)
shared="$here/../data/crypto/oracle"
CHECK_CRATE=trust
export CHECK_CRATE
. "$shared/env.sh"
cd "$here"
src="$RUST_TREE/trust/tests/explorer.rs"
calls='s/verify_root_chain(/record_chain(/g;s/verify_release(/record_release(/g;s/verify_update(/record_update(/g;s/parse_root(/record_root(/g;s/v.verify(/record_ed(\&v,/g'
{
  sed -e '/^\/\/!/d' -e '/^#\[test\]/d' -e "$calls" "$src"
  echo
  sed '/^fn parse_case/,$d' oracle/parse.rs
  cat oracle/packet.rs oracle/harvest.rs
  sed -e "$calls" oracle/cases.rs
  echo 'fn main(){'
  sed -n '/^#\[test\]/{n;s/^fn \([a-z0-9_]*\)().*/println!("case \1"); \1();/p;}' "$src"
  echo 'println!("case boundary");extra();security_edges();println!("case public");public_cases(&RingEd25519Verifier);println!("case bounds");bounds();println!("case bounds2");bounds2();println!("case bounds3");bounds3();println!("case bounds4");bounds4();println!("case bounds5");bounds5();println!("case bounds6");bounds6();println!("case bounds7");bounds7();println!("case bounds8");bounds8();println!("case bounds9");bounds9();println!("case bounds10");bounds10();println!("case bounds11");bounds11();println!("case bounds12");bounds12();println!("case bounds13");bounds13();println!("case bounds14");bounds14();}'
} >"$s/ref/harvest/main.rs"
python3 oracle/edges.py >"$s/edges.txt"
cd "$s"
oracle_cargo run -p exact3-k-harvest >trust.vectors
cut -d' ' -f1 trust.vectors | sort | uniq -c
gzip -dc "$here/oracle/vectors.gz" | cmp - trust.vectors
echo "$(grep -vc '^case ' trust.vectors) vector operations"
