from pathlib import Path
def literal(name):return 'b"'+''.join('\\x%02x'%b for b in Path(name).read_bytes())+'"'
print(f'''pub fn test_space_points() -> u32:
	facets no_gc
	let data: Slice[u8]={literal("points.bin")}
	for i in 0..<516:
		var id=i
		var n: u32=1000
		if i%2!=0: n=64000
		if i==512: id=999
		if i==513: id=63999
		if i>=514:
			n=16
			id=(i-514)*15
		var seed=as_u64(id)
		if game_space_roll(edit state: seed)!=data.read_u64_le(i*44): return 1+i
		for mode in 0..<3:
			var moved: u32=0
			if mode==0: moved=id%9
			let p=game_space_example_point(n:, id:, moved:, clustered: mode==2)
			if not game_space_equal_point(a: p, b: game_space_read_point(data:, at: i*44+8+mode*12)): return 1000+i
	return 0

pub fn test_space_readings() -> u32:
	facets no_gc
	let src: Slice[u8]={literal('examples/kept/readings.txt')}
	let data: Slice[u8]={literal('readings.bin')}
	var at: u32=0
	for i in 0..<183:
		let n=as_u32(data[at])
		let cell: Slice[u8]=data.tail(at+1).take(n)
		at+=n+1
		let r=game_space_reading(src:, cell:, ms: f64_from_bits(data.read_u64_le(at)))
		if not r.found or r.slower!=(data[at+40]!=0): return i+1
		if f64_to_bits(r.base)!=data.read_u64_le(at+8) or f64_to_bits(r.last)!=data.read_u64_le(at+16): return i+200
		if f64_to_bits(r.base_ratio)!=data.read_u64_le(at+24) or f64_to_bits(r.last_ratio)!=data.read_u64_le(at+32): return i+400
		at+=41
	return data.len-at
''')
import struct
data=Path('lines.bin').read_bytes()
p=0
for i in range(9):
    start=p
    for j in range(8):
        p+=4+struct.unpack_from('<I',data,p)[0]
        p+=16+struct.unpack_from('<I',data,p+12)[0]
    content='b"'+''.join('\\x%02x'%b for b in data[start:p])+'"'
    print(f'pub fn test_space_terminal_{i}() -> u32:\n\tfacets no_gc\n\treturn game_space_line_checks(data: {content})')
assert p==len(data)
