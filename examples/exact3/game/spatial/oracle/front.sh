mkdir -p "$dir/front"
python3 oracle/front.py "$dir/front"
(cd "$RUST_TREE/game"; rustc --edition 2021 -O -C overflow-checks=yes "${deps[@]}" "$dir/front/main.rs" -o "$dir/front/trace")
"$dir/front/trace" >"$dir/front/data"
cat "$dir/spatial.lsrk" oracle/front.lsrk >"$dir/front_check.lsrk"
python3 - "$dir/front/data" >>"$dir/front_check.lsrk" <<'PY'
import sys,struct
data=open(sys.argv[1],'rb').read()
p=0
for i in range(32):
    start=p
    p+=24*32
    p+=8+16*struct.unpack_from('<Q',data,p)[0]
    literal='b"'+''.join('\\x%02x'%b for b in data[start:p])+'"'
    print(f'pub fn test_space_front_{i}() -> u32:\n\tfacets no_gc\n\treturn game_space_replay_front(data: {literal}, flags: {i})')
assert p==len(data)
PY
"$LASER" test "$dir/front_check.lsrk" 2>&1 | tee "$dir/front.log"
for mutant in priority farthest room equal_room credit_pick; do
  case "$mutant" in
    priority) change='s/if ties: tie=as_u64(f.arrived)/if not ties: tie=as_u64(f.arrived)/' ;;
    farthest) change='s/if by_near: v=dist/if not by_near: v=dist/' ;;
    equal_room) change='s/z\*z>f.room/z*z>=f.room/' ;;
    room) change='s/return f32_from_bits(n+1)/return f32_from_bits(n)/' ;;
    credit_pick) change='s/if at==words.len or words.len-at<2:/if at==words.len or words.len-at<3:/' ;;
  esac
  sed "$change" "$dir/front_check.lsrk" >"$dir/${mutant}_mutant.lsrk"
  if "$LASER" test "$dir/${mutant}_mutant.lsrk" >"$dir/${mutant}_mutant.log" 2>&1; then exit 1; fi
  grep -m1 'FAIL test_space_front_' "$dir/${mutant}_mutant.log"
done
