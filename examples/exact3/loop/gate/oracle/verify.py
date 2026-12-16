from pathlib import Path
import re
import json
import subprocess


def wasm(c, count):
    source=(c.work/'replay.lsrk').read_text()
    assert source.count('pub fn test_lo_gate_')==count
    (c.work/'probe.lsrk').write_text(source.replace('pub fn test_lo_gate_', '@export_abi\npub fn test_lo_gate_'))
    c.run([c.laser,'build','probe.lsrk','--release','--lean','--target=wasm32','-o','probe.wasm','--json'])
    found=int(c.run(['node',str(Path('oracle/wasm.js').resolve()),'probe.wasm']))
    assert found==count
    return found


def dependent(c):
    data=json.loads(c.run(['cargo','metadata','--offline','--locked','--no-deps','--format-version','1'],cwd=c.tree))
    return [p['name'] for p in data['packages'] if any(d['name']=='exact-loop' for d in p['dependencies'])]


def mutations(c):
    changes=[('doc','b"--doc"','b"--dox"'),('shell','b"||"','b"QQ"'),
             ('text','b"prepare: "','b"prepare! "'),('strict','observed>','observed>='),
             ('default','default:', 'default!'),('triple','value*3','value*2'),
             ('retention','count-7','count-6'),('timeout','charged>=','charged>'),
             ('recount','reply[1]<=limit','reply[1]<limit'),
             ('sleep','state[6]=20000000\n\t\treturn wait','state[6]=19999999\n\t\treturn wait'),
             ('http','b"https://"','b"htpps://"'),('redact','b"<path>"','b"<PATH>"'),
             ('discovery','seconds<30','seconds<29'),('confirm','result+=1024','result+=512'),
             ('failure','b"machine-limit:"','b"machine_limit:"'),
             ('receipt','if matches: return 1','if matches: return 0'),
             ('admission','and not refused','and refused'),
             ('qualify','not failed or confirmed','not failed and confirmed'),
             ('abandoned-index','p: b"run-"','p: b"bad-"'),
             ('pending-leader','leader=j','leader=i'),
             ('unit-order','rows[3*prev]<rows[3*i]','rows[3*prev]>rows[3*i]'),
             ('save','not dry and','dry and'),('load','retained>3','retained>=3')]
    results={}
    for name,old,new in changes:
        assert c.source().count(old)==1,old
        results[name]=c.replay(c.source().replace(old,new),True)
    return results
