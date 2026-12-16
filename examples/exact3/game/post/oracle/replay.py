import struct, collections
groups = collections.defaultdict(list)
for row in open("oracle/vectors"):
    key,*args = row.split()
    groups[key].append(list(map(int,args)))

def table(name, rows):
    data = b"".join(struct.pack("<I",v) for row in rows for v in row)
    print(f'const gp_{name}_cases: Slice[u8]=b"' + ''.join(f'\\x{v:02x}' for v in data) + '"')
    print(f'pub fn test_gp_{name}() -> u32:\n\tfacets no_gc, fuel')
    print(f'\tfor i in 0..<{len(rows)}:\n\t\tlet p=i*{4*len(rows[0])}')
    print(f'\t\tlet data=gp_{name}_cases')

table('tone',groups.pop('tone'))
print("""		let x=f32_from_bits(data.read_u32_le(p))
		for j in 0..<3:
			if f32_to_bits(gp_tone(curve: j, x: x))!=data.read_u32_le(p+4+(j*4)): return i+1
	return 0""")
table('values',groups.pop('values'))
print("""		var dst: FixedArray[u32,25]=fixed_new()
		let n=gp_values(effect: data.read_u32_le(p), preset: data.read_u32_le(p+4), exposure: data.read_u32_le(p+8), edit dst: dst.as_mut_slice())
		if n!=data.read_u32_le(p+12): return i+1
		for j in 0..<n:
			if dst[j]!=data.read_u32_le(p+16+(j*4)): return i+1
	return 0""")
table('steps',groups.pop('steps'))
print("""		var dst: FixedArray[u32,10]=fixed_new()
		if not gp_step(effect: data.read_u32_le(p), index: data.read_u32_le(p+4), source: data.read_u32_le(p+8), edit dst: dst.as_mut_slice()): return i+1
		for j in 0..<10:
			if dst[j]!=data.read_u32_le(p+12+(j*4)): return i+1
	return 0""")
table('preset',groups.pop('preset'))
print("""		var dst: FixedArray[u32,27]=fixed_new()
		var empty: FixedArray[u32,1]=fixed_new()
		var shadow: FixedArray[u32,9]=fixed_new()
		let mode=data.read_u32_le(p)
		let op=data.read_u32_le(p+4)
		if not gp_preset(mode:, exposure: data.read_u32_le(p+12), edit dst: dst.as_mut_slice()): return i+1
		if op>=4:
			let n=gp_values(effect: 8, preset: 0, exposure: 0, edit dst: shadow.as_mut_slice())
			if not gp_edit(effect: 8, value: shadow.as_slice(), edit dst: dst.as_mut_slice()): return i+1
		if op!=0 and op!=4:
			let ids: Slice[u8]=b"X\\x06\\x07\\x00X\\x08"
			if not gp_edit(effect: as_u32(ids[op]), value: empty.as_slice().take(0), edit dst: dst.as_mut_slice()): return i+1
		if dst[26]!=data.read_u32_le(p+8): return i+1
		for j in 0..<5:
			if dst[13+j]!=data.read_u32_le(p+12+(j*4)): return i+1
		for j in 0..<4:
			if dst[22+j]!=data.read_u32_le(p+32+(j*4)): return i+1
		if dst[21]!=data.read_u32_le(p+48): return i+1
		for j in 0..<3:
			if dst[j]!=data.read_u32_le(p+52+(j*4)): return i+1
			if dst[18+j]!=data.read_u32_le(p+64+(j*4)): return i+1
		if dst[3]!=data.read_u32_le(p+76): return i+1
	return 0""")
table('agx',groups.pop('agx'))
print("""		var dst: FixedArray[f32,3]=fixed_new()
		let ok=gp_agx(exposure: f32_from_bits(data.read_u32_le(p)), contrast: f32_from_bits(data.read_u32_le(p+4)), saturation: f32_from_bits(data.read_u32_le(p+8)), red: f32_from_bits(data.read_u32_le(p+12)), green: f32_from_bits(data.read_u32_le(p+16)), blue: f32_from_bits(data.read_u32_le(p+20)), edit dst: dst.as_mut_slice())
		if not ok: return i+1
		for j in 0..<3:
			if f32_to_bits(dst[j])!=data.read_u32_le(p+24+(j*4)): return i+1
	return 0""")
table('declarations',groups.pop('declarations'))
print("""		let depth=data.read_u32_le(p+8)!=0
		let depths=data.read_u32_le(p+4)
		var code=gp_validate(reads: data.read_u32_le(p),depths:,depth:,filtered: data.read_u32_le(p+12)!=0)
		if code==0:
			let level=gp_minimum(previous: 256,level: data.read_u32_le(p+20),scratch: data.read_u32_le(p+16)!=0)
			code=gp_finish(depth:,seen: depths>0,minimum: level)
		if code!=data.read_u32_le(p+24): return i+1
	return 0""")
assert not groups
