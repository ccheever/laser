from pathlib import Path
lines=Path("oracle/grid.tsv").read_text().splitlines()
for j in range(0,len(lines),12):
    print(f"pub fn test_cc_grid{j}() -> bool:")
    for line in lines[j:j+12]:
        a,b,c=line.split()
        print(f"\tif cc_grid(core: f64_from_bits({a}), reference: f64_from_bits({b}))!={c}: return false")
    print("\treturn true")
def lit(s):
    return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92) else f'\\x{c:02x}' for c in s)+'"'
print("""fn cc_try_source(mode: u32, src, want: Slice[u8], ok: bool) -> bool:
	facets fuel
	var a: FixedArray[u8, 2048]=fixed_new()
	var b: FixedArray[u8, 2048]=fixed_new()
	let steps=cc_steps(mode)
	var n=cc_source(mode:, step: 0, s: src, edit dst: a.as_mut_slice())
	if n==EC_SHORT: return not ok
	if steps>1:
		n=cc_source(mode:, step: 1, s: a.as_slice().take(n), edit dst: b.as_mut_slice())
		if n==EC_SHORT: return not ok
		if steps==2: return ok and n==want.len and b.as_slice().eq_at(0, want)
		n=cc_source(mode:, step: 2, s: b.as_slice().take(n), edit dst: a.as_mut_slice())
		if n==EC_SHORT: return not ok
	return ok and n==want.len and a.as_slice().eq_at(0, want)
""")
for i,line in enumerate(Path('oracle/source.tsv').read_text().splitlines()):
    m,s,r=line.split('\t')
    print(f'pub fn test_cc_source{i}() -> bool:')
    print(f'\treturn cc_try_source(mode: {m}, src: {lit(bytes.fromhex(s))}, want: {lit(bytes.fromhex(r.replace("-","")))}, ok: {str(r!="-").lower()})')
