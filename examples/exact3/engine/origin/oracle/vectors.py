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

def catalog_edges():
    """Rebuild the audited enum layouts independently from the digest parts."""
    import hashlib, struct
    def word(n): return struct.pack('<I',n)
    def text(s): return word(len(s))+s.encode()
    results=[]
    for count in (9,10,11,1000,3,2):
        fields=[('id',4,0),('n',2,0),('st',4,count)]
        key,second=0,0xffffffff
        parts=['notes','id']
        if count==3:
            fields.reverse()
            key=2
        if count==2:
            fields=[fields[0],fields[2],('val',4,11),fields[1]]
            second=3
            parts+=['served-v2','2','key','n']
        data=struct.pack('<7I',64 if count==2 else 0,0,len(fields),key,second,0xffffffff,0)+text('notes')
        for name,kind,n in fields:
            members=['m'+str(i) for i in range(n)]
            data+=word(kind)+word(0)+text(name)+word(0)+word(n)+b''.join(map(text,members))
            parts.append(name)
            parts+=['enum',str(n),*members] if n else ['number' if kind==2 else 'string']
        digest=hashlib.sha256(b''.join(struct.pack('>I',len(s))+s.encode() for s in parts)).hexdigest()[:8]
        if count in (10,1000): assert digest=={10:'1b4db809',1000:'b583e1d5'}[count]
        results.append(f'''
@export_abi
pub fn test_eo_enum_{count}() -> bool:
	let data={literal(data)}
	var dst: FixedArray[u32, 26]=fixed_new()
	if eo_shape_id(data)!=0x{digest}: return false
	if eo_descriptor(s: data, app: b"a", edit dst: dst.as_mut_slice())!={14+3*len(fields)}: return false
	return dst[1]==0x{digest} and dst[5]=={key+1} and dst[6]=={4 if count==2 else 0}
''')
    return ''.join(results)
