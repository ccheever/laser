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
assert not groups
