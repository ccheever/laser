"""Independent bit checks on the actor and lighting input surfaces."""
import json,os,subprocess,sys
from pathlib import Path as P
name=P.cwd().name
out=P(os.environ['CARGO_TARGET_DIR'])/('port-'+name)
art=P(sys.argv[1]) if len(sys.argv)>1 else out/'artifacts.jsonl'
dirs=set()
libs={}
for line in art.read_text().splitlines():
    if not line.startswith('{'):continue
    row=json.loads(line)
    for f in row.get('filenames',[]):
        if f.endswith(('.rlib','.so','.dylib')):dirs.add(P(f).parent)
        if f.endswith('.rlib'):libs[row['target']['name']]=f
src=out/'edges.rs'
source=P('oracle/extra.rs').read_text()
deps=[name]
if name=='sky':
    deps.extend(['3d','core'])
    original=P('oracle/storm.rs').read_text()
    source=original[:original.index('pub fn storm()')]+source
src.write_text(source)
lib=out/'libedge_k.rlib'
subprocess.run(['rustc','--edition=2021','--crate-name','edge_k','--crate-type=rlib',out/'abi'/(name+'.rs'),'-L','native='+str(out),'-l','static='+name,'-o',lib],check=True)
args=['rustc','--edition=2021','-O',src,'--extern','k='+str(lib),'-o',out/'edge-probe']
for d in sorted(dirs):args+=['-L','dependency='+str(d)]
for dep in deps:
    target='exact_game_'+dep
    args+=['--extern',target+'='+libs[target]]
subprocess.run(args,check=True)
subprocess.run([out/'edge-probe'],check=True)
