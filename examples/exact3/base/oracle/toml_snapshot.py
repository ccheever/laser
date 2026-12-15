"""Replay the checked TOML vectors using the current base dependency graph."""
import os, json, re, sys, shutil, hashlib, tempfile
from pathlib import Path as P
import subprocess as sp
work = P(sys.argv[1])
d = P(tempfile.mkdtemp(dir=os.environ['CARGO_TARGET_DIR'],prefix='toml-snapshot-'))
laser = os.environ['LASER']
bodies=[]
for f in ['fields','text','number','toml/position','toml/reader']:
    p = P(f+'.lsrk')
    shutil.copy(p,d/p.name)
    bodies.append(re.sub(r'(?m)^from .*\n','',p.read_text()).replace('pub record ','record '))
source = (work/'reader.lsrk').read_text()
replay = (work/'replay.lsrk').read_text()
assert replay.startswith(source)
tests = replay[len(source):]+'\n'+P('oracle/toml_edges.lsrk').read_text()
consumer = d/'consumer.lsrk'
consumer.write_text(P('toml/oracle/imports.lsrk').read_text()+P('toml/oracle/contracts.lsrk').read_text()+'\n'+P('oracle/toml_edges.lsrk').read_text())
def run(*args):
    return sp.check_output(args,text=True)
out = {'imports': json.loads(run(laser,'test',consumer,'--json'))}
print(out,flush=True)
assert out['imports']['passed']==2
src = d/'replay.lsrk'
src.write_text('\n'.join(bodies)+'\n'+tests)
out['source_sha256']=hashlib.sha256(src.read_bytes()).hexdigest()
out['replay']=json.loads(run(laser,'test',src,'--json'))
print(out['replay'],flush=True)
assert out['replay']['passed']==189
for t in ['native64','wasm32']:
    v=json.loads(run(laser,'verify',src,'--target='+t,'--lean','--json'))
    assert v['ok'] and v['lean_certify_ok']
    out[t]=[v['lean_approved_sites'],v['lean_total_sites']-v['lean_approved_sites']]
run(laser,'build',src,'--target=wasm32','--lean','--release','-o',d/'test.wasm')
out['wasm_tests']=int(run('node','toml/oracle/wasm.js',d/'test.wasm'))
assert out['wasm_tests']==189
print(json.dumps(out))
