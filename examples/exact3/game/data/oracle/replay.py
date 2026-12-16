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
    # Families for the shared modules replay in shared/oracle/replay.py.
    if name.startswith('gds'): continue
    families.setdefault(name,[]).append(bytes.fromhex(data))
used={}
# A compact deterministic selection for negative controls. All records
# are mandatory in the main run, including the long migration scans.
small={'sort':list(range(4)),'messages':list(range(len(families['messages']))),'chunks':list(range(23)),'seq':[0],'seqskip':list(range(5)),'about':list(range(5)),'grown':list(range(5)),'boundary':list(range(64)),'plans':list(range(32)),'typed':list(range(4)),'records':[0],'defaults':[0,1,2],'view':list(range(len(families['view']))),'debugview':[0,1,2,6,13,14,15,16,17,26,29,30],'pathname':list(range(12)),'evolve':list(range(6)),'evolution':list(range(512)),'convert':list(range(len(families['convert']))),'dupconvert':list(range(len(families['dupconvert']))),'wire':[0],'sipword':list(range(64)),'spans':[9,11,12,13],'error':list(range(7)),
       'schema':[0,1,2,-2,-1],'slot':list(range(13))+[-2],'skip':[0,2],
       'loose':[0,1],'merge':[0,2],'rewrite':[0,1,2,3,4,5],'fixed':[3,4],
       'metadata':[0],'marker':list(range(17)),'cap':[0],'refusal':[0,1,2,3,4,5,6,7]}
def write_pages(f, groups):

    f.write(tests)
    for name,rows in groups.items():
        if 'fn gd_replay_'+name+'(' not in tests:
            raise ValueError('no replay for '+name)

        # GD_PAGE=1 gives each row its own test while debugging.
        size=int(os.environ.get('GD_PAGE',256))
        for start in range(0,len(rows),size):
            page=rows[start:start+size]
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

# Each offset selects a payload byte, leaving lengths, errors and counters
# untouched. These negative controls exercise the comparer itself.
mismatches=[('digits',0,12),('digits',0,-1),('join',3,-1),('fields',0,-1),
            ('search',-1,-1),('list',3,-1),('fixed',1,-1),('rewrite',2,-1),
            ('refusal',0,-1),('schema',-2,-1),('slot',0,-33),('convert',0,-1),
            ('convert',1,-5),('error',0,-1)]
with (d/'replay.lsrk').open('a') as f:
    for i,(name,row,pos) in enumerate(mismatches):
        if not name in families: continue
        data=bytearray(families[name][row])
        data[pos]^=1
        literal=''.join(f'\\x{x:02x}' for x in data)
        f.write(f'''
@export_abi
pub fn test_gd_bad_{name}_{i}() -> bool:
	return not gd_replay_{name}(b"{literal}")
''')
