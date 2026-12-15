mkdir -p "$dir/exact"
cp oracle/exact.rs "$dir/exact/main.rs"
cp "$RUST_TREE/game/spatial/tests/spatial/exact.rs" "$dir/exact/exact.rs"
echo 'impl Big {pub fn bytes(self)->Vec<u8>{self.0.iter().flat_map(|w|w.to_le_bytes()).collect()}}' >>"$dir/exact/exact.rs"
(cd "$RUST_TREE/game"; rustc --edition 2021 -O -C overflow-checks=yes "${deps[@]}" "$dir/exact/main.rs" -o "$dir/exact/trace")
"$dir/exact/trace" >"$dir/exact/data"
cat types.lsrk exact.lsrk oracle/exact.lsrk >"$dir/exact_check.lsrk"
python3 - "$dir/exact/data" >>"$dir/exact_check.lsrk" <<'PY'
import sys
data=open(sys.argv[1],'rb').read()
assert len(data)==64*574
for i in range(8):
    literal='b"'+''.join('\\x%02x'%b for b in data[i*4592:(i+1)*4592])+'"'
    print(f'pub fn test_space_exact_{i}() -> u32:\n\tfacets no_gc\n\treturn game_space_exact_trace(data: {literal})')
PY
"$LASER" test "$dir/exact_check.lsrk" 2>&1 | tee "$dir/exact.log"
for mutant in carry subnormal root_bound; do
  case "$mutant" in
    carry) change='s/carry=v>>32/carry=v>>33/' ;;
    subnormal) change='s/var m=bits&0x7fffff/var m=bits\&0x7ffffe/' ;;
    root_bound) change='s/var after=mag+1/var after=mag-%1/' ;;
  esac
  sed "$change" "$dir/exact_check.lsrk" >"$dir/${mutant}_mutant.lsrk"
  if "$LASER" test "$dir/${mutant}_mutant.lsrk" >"$dir/${mutant}_mutant.log" 2>&1; then exit 1; fi
  grep -m1 'FAIL test_space_exact_' "$dir/${mutant}_mutant.log"
done
