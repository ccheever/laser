mkdir -p "$dir/policy"
python3 - "$RUST_TREE/game/spatial/src/query.rs" "$dir/policy/order.rs" <<'PY'
import sys
s=open(sys.argv[1]).read()
s=s[s.index('#[derive(Clone, Default)]\nstruct Order'):s.index('/// Refuses a batch')]
open(sys.argv[2],'w').write(s+'''
fn main(){
    use std::io::Write;
    let mut out=std::io::BufWriter::new(std::io::stdout());
    let mut order=Order::default();
    let mut seed=1234567u64;
    for (n,r) in [(0,1),(1,1),(2,1),(7,1),(129,2),(255,5),(256,20)]{
        let mut list=vec![];
        for _ in 0..n{
            seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            list.push(pair((seed%r) as u32,((seed>>32)%37) as u32));
        }
        let orig=list.clone();
        order.sort(&mut list,r as usize);
        for size in [orig.len(),list.len()]{out.write_all(&(size as u32).to_le_bytes()).unwrap();}
        for v in orig.iter().chain(list.iter()){out.write_all(&v.to_le_bytes()).unwrap();}
    }
}
''')
PY
(cd "$RUST_TREE/game"; rustc --edition 2021 -O -C overflow-checks=yes "$dir/policy/order.rs" -o "$dir/policy/trace")
"$dir/policy/trace" >"$dir/policy/data"
cat "$dir/spatial.lsrk" oracle/policy.lsrk >"$dir/policy_check.lsrk"
python3 - "$dir/policy/data" >>"$dir/policy_check.lsrk" <<'PY'
import sys
literal='b"'+''.join('\\x%02x'%b for b in open(sys.argv[1],'rb').read())+'"'
print('pub fn test_space_policy_order() -> u32:\n\tfacets no_gc\n\treturn game_space_word_trace(data: '+literal+')')
PY
"$LASER" test "$dir/policy_check.lsrk" 2>&1 | tee "$dir/policy.log"
for mutant in unique revise late; do
  case "$mutant" in
    unique) change='s/if not unique: return n/if unique: return n/' ;;
    revise) change='s/if same: return 0/if same: return 2/' ;;
    late) change='s/(every and not by_mask)/(every or by_mask)/' ;;
  esac
  sed "$change" "$dir/policy_check.lsrk" >"$dir/${mutant}_mutant.lsrk"
  if "$LASER" test "$dir/${mutant}_mutant.lsrk" >"$dir/${mutant}_mutant.log" 2>&1; then exit 1; fi
  grep -m1 'FAIL test_space_policy_' "$dir/${mutant}_mutant.log"
done
