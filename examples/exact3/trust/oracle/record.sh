source /Users/ccheever/k-port/lanes/crypto/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/trust"
source ../data/crypto/oracle/env.sh
src="$LANE_ROOT/rust/trust/tests/explorer.rs"
{
  sed -e '/^\/\/!/d' -e '/^#\[test\]/d' -e 's/verify_root_chain(/record_chain(/g;s/verify_release(/record_release(/g;s/verify_update(/record_update(/g;s/parse_root(/record_root(/g;s/v.verify(/record_ed(\&v,/g' "$src"
  echo
  sed '/^fn parse_case/,$d' oracle/parse.rs
  cat oracle/packet.rs oracle/harvest.rs
  echo 'fn main(){'
  sed -n '/^#\[test\]/{n;s/^fn \([a-z0-9_]*\)().*/println!("case \1"); \1();/p;}' "$src"
  echo 'println!("case boundary");extra();security_edges();}'
} >"$s/explorer.rs"
python3 oracle/edges.py >"$s/edges.txt"
cd "$s"
ring=$(cargo build --manifest-path ref/Cargo.toml --offline --locked --release --message-format=json | python3 -c 'import sys,json; print(next(a["filenames"][0] for a in list(map(json.loads,sys.stdin)) if a.get("target",{}).get("name")=="ring"))')
rustc -O -C lto=thin -C panic=abort --edition=2021 -L dependency="$deps" --extern ring="$ring" --extern exact_trust="$CARGO_TARGET_DIR/release/libexact_trust.rlib" explorer.rs -o harvest-trust
./harvest-trust >trust.vectors
cut -d' ' -f1 trust.vectors | sort | uniq -c
gzip -dc "$LANE_ROOT/laser/examples/exact3/trust/oracle/vectors.gz" | cmp - trust.vectors
echo "$(grep -vc '^case ' trust.vectors) vector operations"
