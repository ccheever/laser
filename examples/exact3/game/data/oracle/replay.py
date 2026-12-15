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
# A compact deterministic selection for negative controls. All records
# are mandatory in the main run, including the long migration scans.
small={'view':list(range(32)),'convert':list(range(36)),'wire':[0],'spans':[9],'error':list(range(7)),
       'schema':[0,1,2,-2,-1],'slot':list(range(13))+[-2],'skip':[0,2],
       'loose':[0,1],'merge':[0,2],'rewrite':[0,1],'fixed':[3,4],
       'metadata':[0],'cap':[0],'refusal':[0,1,2,3,4,5,6,7]}
def write_pages(f, groups):

    f.write(tests)
    for name,rows in groups.items():
        if 'fn gd_replay_'+name+'(' not in tests:
            raise ValueError('no replay for '+name)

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
with (d/'controls.lsrk').open('w') as f:
    write_pages(f,{k:[families[k][i] for i in ix] for k,ix in small.items()})
with (d/'replay.lsrk').open('w') as f:
    write_pages(f,families)
used={k:len(rows) for k,rows in families.items()}
(d/'replay.json').write_text(json.dumps(used))
print('replay',sum(used.values()),used)
