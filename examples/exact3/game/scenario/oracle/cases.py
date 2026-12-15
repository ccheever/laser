"""Identical framing for harvested and committed vectors."""
import collections, struct

def cases(raw, ev):
    groups=collections.defaultdict(list)
    for line in raw.splitlines():
        kind, data=line.split()
        groups[kind].append(bytes.fromhex(data))
    ev['vectors']={k:len(rows) for k,rows in groups.items()}
    tests={}
    for kind,rows in groups.items():
        tests[kind]=''
        for offset in range(0,len(rows),32):
            batch=rows[offset:offset+32]
            buf=b''.join(struct.pack('<I',len(row))+row for row in batch)
            literal=''.join(f'\\x{b:02x}' for b in buf)
            tests[kind]+=f'''
@export_abi
pub fn test_sc_{kind}_{offset}() -> bool:
	let buf=b"{literal}"
	var at: u32=0
	for j in 0..<{len(batch)}:
		let n=buf.read_u32_le(at)
		let tail=buf.tail(at+4)
		if not sc_check_{kind}(tail.take(n)): return false
		at+=4+n
	return at==buf.len
'''
    return tests
