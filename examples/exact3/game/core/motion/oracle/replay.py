import json, os, platform, subprocess
from pathlib import Path
here = Path(os.environ["here"])
def literal(b):
    return 'b"' + ''.join(f'\\x{x:02x}' for x in b) + '"'
assert Path("generated.wgsl").read_bytes()==Path("sampling.wgsl").read_bytes()
code = Path("sampling.lsrk").read_text() + (here/"guards.lsrk").read_text() + (here/"oracle/refusals.lsrk").read_text() + (here/"oracle/odd-phase.lsrk").read_text() + Path("particle.lsrk").read_text() + (here/"oracle/replay.lsrk").read_text()
counts={}
for kind,stride,batch in [('refusals',40,672),('words',28,225),('ease',32,504),('mix',8,1025),('channel',3,8192),('sample',64,4096)]:
    rows = Path(kind+".bin").read_bytes()
    assert len(rows)%stride==0
    counts[kind]=len(rows)//stride
    for i in range(0,len(rows),stride*batch):
        args=literal(rows[i:i+stride*batch])
        if kind=="channel": args=f'rows: {args}, first: {i//stride}'
        code+=f'pub fn test_gc_{kind}_{i//stride}() -> bool:\n\treturn gc_motion_{kind}({args})\n'
Path("tests.lsrk").write_text(code)
print(counts,flush=True)
subprocess.run([os.environ["LASER"],"test","tests.lsrk"],check=True)
small=code[:code.index('pub fn test_gc_channel_')]
rows=Path('sample.bin').read_bytes()
selected=rows[:64*1600]+rows[64*5400:64*5800]+rows[64*27000:64*27380]+rows[-64*200:]
small+=f'pub fn test_gc_small() -> bool:\n\treturn gc_motion_sample({literal(selected)})\n'
Path('small.lsrk').write_text(small)
Path('counts.json').write_text(json.dumps(counts))
