"""Frame and page the raw Rust answers. No expected values computed here."""
from pathlib import Path
import os,struct,json,re
d=Path(os.environ['S'])
tests=Path('oracle/replay.lsrk').read_text()
for f in sorted(Path('oracle').glob('replay_*.lsrk')):
    tests+=f.read_text()
families={}
for line in (d/'vectors.txt').read_text().splitlines():
    name,data=line.split()
    families.setdefault(name,[]).append(bytes.fromhex(data))
used={}
with (d/'replay.lsrk').open('w') as f:
    f.write(tests)
    for name,rows in families.items():
        if 'fn gd_replay_'+name+'(' not in tests:
            print('pending',name,len(rows))
            continue
        used[name]=len(rows)
        for start in range(0,len(rows),256):
            page=rows[start:start+256]
            blob=b''.join(struct.pack('<I',len(row))+row for row in page)
            literal=''.join(f'\\x{x:02x}' for x in blob)
            f.write(f'''
@export_abi
pub fn test_gd_rust_{name}_{start}() -> bool:
	let data=b"{literal}"
	var at: u32=0
	for i in 0..<{len(page)}:
		let n=data.read_u32_le(at)
		let tail=data.tail(at+4)
		if not gd_replay_{name}(tail.take(n)): return false
		at=at+4+n
	return at==data.len
''')
(d/'replay.json').write_text(json.dumps(used))
print('replay',sum(used.values()),used)
