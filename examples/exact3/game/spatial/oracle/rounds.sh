mkdir -p "$dir/rounds"
python3 oracle/rounds.py "$dir/rounds"
(cd "$RUST_TREE/game"; rustc --edition 2021 -O -C overflow-checks=yes "${deps[@]}" "$dir/rounds/main.rs" -o "$dir/rounds/trace")
"$dir/rounds/trace" >"$dir/rounds/data"
cat "$dir/spatial.lsrk" oracle/rounds.lsrk >"$dir/rounds_check.lsrk"
python3 - "$dir/rounds/data" >>"$dir/rounds_check.lsrk" <<'PY'
import sys,struct
data=open(sys.argv[1],'rb').read()
p=0
for rays,n,size,step in [('false',96,20,12),('true',48,28,24)]:
    for i in range(0,n,16):
        start=p
        for j in range(16):p+=size+step*struct.unpack_from('<I',data,p+size-4)[0]
        literal='b"'+''.join('\\x%02x'%b for b in data[start:p])+'"'
        print(f'pub fn test_space_rounds_{rays}_{i}() -> u32:\n\tfacets no_gc\n\treturn game_space_check_rounds(data: {literal}, rays: {rays}, count: 16)')
assert p==len(data)
PY
"$LASER" test "$dir/rounds_check.lsrk" 2>&1 | tee "$dir/rounds.log"
for mutant in shell speed budget stretches; do
  case "$mutant" in
    stretches) change='s/x>=18446744073709551616.0/x>=9223372036854775808.0/'; name=stretch_width ;;
    shell) change='s/radius: radius-1/radius: radius/'; name=rounds_false ;;
    speed) change='s@w.step=cell_size/game_space_magnitude(v: d)@w.step=cell_size@'; name=rounds_true ;;
    budget) change='s/if n>budget and/if n>=budget and/'; name=job_bounds ;;
  esac
  sed "$change" "$dir/rounds_check.lsrk" >"$dir/${mutant}_mutant.lsrk"
  if "$LASER" test "$dir/${mutant}_mutant.lsrk" >"$dir/${mutant}_mutant.log" 2>&1; then exit 1; fi
  grep -m1 "FAIL test_space_$name" "$dir/${mutant}_mutant.log"
done
