from pathlib import Path
import struct
post=[]
scale=[]
for line in Path('oracle/plans.txt').read_text().splitlines():
    kind,*values=line.split()
    row=list(map(int,values))
    if kind=='post':
        assert len(row)==3+6*row[2]
        post.extend(row)
    else:
        assert kind=='scale' and len(row)==7+row[6]
        scale.append(row+[0]*(10-len(row)))
def const(name,data):
    print('const '+name+': Slice[u8]=b"'+''.join(f'\\x{v:02x}' for v in data)+'"')
const('gp_pass_vectors',bytes(post))
const('gp_size_vectors',b''.join(struct.pack('<10I',*r) for r in scale))
print("""pub fn test_gp_plans() -> u32:
	facets no_gc, fuel
	let data=gp_pass_vectors
	var at: u32=0
	var row: FixedArray[u32,6]=fixed_new()
	for i in 0..<1280:
		let n=as_u32(data[at])
		let f=as_u32(data[at+1])
		let size=as_u32(data[at+2])
		at+=3
		for j in 0..<size+1:
			let got=gp_schedule(count: n,at: j,lit: (f&1)!=0,linear: (f&16)!=0,need_depth: (f&32)!=0,coverage: (f&128)!=0,reverse: (f&2)!=0,skip: (f&4)!=0,narrow: (f&8)!=0,hud: (f&64)!=0,edit row: row.as_mut_slice())
			if j==size:
				if got!=0: return i+1
				break
			if got!=1: return i+1
			for k in 0..<6:
				if row[k]!=as_u32(data[at]): return i+1
				at+=1
	if at!=data.len: return 1281
	return 0

pub fn test_gp_sizes() -> u32:
	facets no_gc, fuel
	let data=gp_size_vectors
	for i in 0..<192:
		let p=i*40
		let f=data.read_u32_le(p+12)
		var dims: FixedArray[u32,2]=fixed_new()
		let scaled=gp_scaled(width: data.read_u32_le(p),height: data.read_u32_le(p+4),percent: data.read_u32_le(p+8),skipped: (f&1)!=0,edit size: dims.as_mut_slice())
		if dims[0]!=data.read_u32_le(p+16) or dims[1]!=data.read_u32_le(p+20): return i+1
		let n=data.read_u32_le(p+24)
		for j in 0..<n+1:
			let v=gp_scale_order(index: j,scaled:,hud: (f&2)!=0)
			if j==n:
				if v!=0: return i+1
				break
			if v!=data.read_u32_le(p+28+j*4): return i+1
	return 0""")
