"""Replay in bounded blocks to keep each Pilot invocation within its fuel."""
from collections import Counter
import os, json, subprocess
from pathlib import Path
here = Path(__file__).resolve().parent
code = Path('pose.lsrk').read_text() + (here/'replay.lsrk').read_text()
Path('replay.lsrk').write_text(code)
roots = Path('roots.bin').read_bytes()
assert len(roots)==404*88
calls=[]
cases={}
for file in sorted(Path('trace').iterdir()):
    name,data=file.read_bytes().split(b'\n',1)
    assert len(data)%264==0
    cases[name.decode()]=len(data)//264
    calls.extend(data[i:i+264] for i in range(0,len(data),264))
assert set(v[0] for v in calls)==set(range(11))
Path('packets.bin').write_bytes(b''.join(calls))
escape=[f'\\x{i:02x}' for i in range(256)]
def test(name, fn, data):
    literal=''.join(map(escape.__getitem__,data))
    return f'\npub fn test_gc_pose_{name}() -> u32:\n\treturn gc_pose_{fn}(b"{literal}")\n'
def run(text):
    Path('tests.lsrk').write_text(text)
    result = subprocess.run([os.environ['LASER'],'test','tests.lsrk','--json'],stdout=subprocess.PIPE,text=True)
    print(result.stdout,flush=True)
    result.check_returncode()
    report=json.loads(result.stdout)
    assert report['ok'] and report['arms']==['native-o3','native-asan-ubsan','pilot']
    return report['passed']

blocks=[test('roots','roots',roots),test('data','data_vectors',Path('data.bin').read_bytes())]
for i in range(0,len(calls),64):
    blocks.append(test(str(i),'packets',b''.join(calls[i:i+64])))
print(len(calls),'packets',len(blocks),'blocks',flush=True)
passed=sum(run(code+''.join(blocks[i:i+30])) for i in range(0,len(blocks),30))
assert passed==len(blocks)
Path('replay.json').write_text(json.dumps(dict(cases=cases,blocks=passed,packets=len(calls),
    per_op=Counter(c[0] for c in calls),roots=len(roots)//88),indent=2))
