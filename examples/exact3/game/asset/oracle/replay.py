import collections, json, os, struct
from pathlib import Path
d=Path(os.environ['S'])
groups=collections.defaultdict(list)
for line in (d/'vectors').read_text().splitlines():
    name,data=line.split()
    groups[name].append(bytes.fromhex(data))
(d/'counts.json').write_text(json.dumps({k:len(v) for k,v in groups.items()}))
with (d/'suite.lsrk').open('w') as f:
    f.write((d/'asset.lsrk').read_text())
    for path in sorted(Path('oracle').glob('replay*.lsrk')):
        if path.name=="replay_example.lsrk":
            f.write(Path("asset_refusals_wasm.lsrk").read_text()+"\n")
        f.write(path.read_text())
    for name,rows in groups.items():
        step={"motion":1,"wire":32,"variants":4,"delivery":1}.get(name,128)
        for start in range(0,len(rows),step):
            page=rows[start:start+step]
            blob=b''.join(struct.pack('<I',len(r))+r for r in page)
            literal=''.join(f'\\x{x:02x}' for x in blob)
            f.write(f'''
@export_abi
pub fn test_ga_{name}_{start}() -> bool:
	let data=b"{literal}"
	var at: u32=0
	for i in 0..<{len(page)}:
		let n=data.read_u32_le(at)
		let tail=data.tail(at+4)
		if not ga_replay_{name}(tail.take(n)): return false
		at+=4+n
	return at==data.len
''')
    for name,ty,skip in [('verdicts','u64',8),('model_verdicts','u64',8),('motion_counts','u32',4)]:
        data=groups[name][0][skip:]
        literal=''.join(f'\\x{x:02x}' for x in data)
        f.write(f'''
@export_abi
pub fn ga_example_{name}() -> {ty}:
	return ga_{name}(b"{literal}")
''')
