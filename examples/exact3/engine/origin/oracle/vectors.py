def literal(b):
    return 'b"'+''.join(f'\\x{n:02x}' for n in b)+'"'

def cases(data):
    fields=bytearray()
    clocks=bytearray()
    for row in data.splitlines():
        tag,x,*v=row.split()
        if tag=='field':
            fields.extend(int(x).to_bytes(4,'little'))
            fields.extend(int(v[0]).to_bytes(4,'little'))
        elif tag=='clock':
            a,b,c,n=v
            clocks.extend([int(x),a=='true',b=='true',c=='true',int(n)])
        else: raise ValueError(row)
    return f'''
@export_abi
pub fn test_eo_fields() -> bool:
	let s={literal(fields)}
	for i in 0..<{len(fields)//8}:
		if eo_field_number(place: s.read_u32_le(i*8))!=s.read_u32_le(i*8+4): return false
	return true

@export_abi
pub fn test_eo_clocks() -> bool:
	let s={literal(clocks)}
	for i in 0..<{len(clocks)//5}:
		let x=i*5
		let c=eo_from_bits(bits: as_u32(s[x]))
		if c.wall!=(s[x+1]!=0) or c.elapsed!=(s[x+2]!=0) or c.wake!=(s[x+3]!=0): return false
		if eo_bits(wall: c.wall, elapsed: c.elapsed, wake: c.wake)!=as_u32(s[x+4]): return false
	return true
'''

