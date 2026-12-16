"""Survey a changed module with an isolated fixed-vector Wasm replay first."""
from pathlib import Path
import csv
import hashlib
import json
import os
import shutil
import subprocess
import tempfile

def sha(data):
    return hashlib.sha256(data).hexdigest()

def inputs(source,providers,tests):
    graph=dict(source=sha(source.read_bytes()),tests=sha(tests.encode()),providers=sha(providers.encode()))
    if 'from "types.lsrk"' in providers+source.read_text():
        graph['types']=sha(Path('../types.lsrk').read_bytes())
    return graph

def run(work,env,source,tests,providers='\n'):
    name=source.stem
    rows=Path('oracle')/(name+'.tsv')
    cache=rows.with_suffix('.json')
    count=tests.count('pub fn test_at_')
    pre='if [ -f "${LANE_ROOT:-}/lane-env.sh" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
    pre+=f'cat {source.name} providers tests > survey.lsrk && '
    fast=pre+f'"$LASER" build survey.lsrk --target=wasm32 -o cases.wasm && node wasm.js cases.wasm {count}'
    native=pre+'"$LASER" test survey.lsrk --json --pilot-fuel 100000000 --native-timeout-ms 3600000'
    cmd=['kmutate',source.name,'--root','.','--max','40','--jobs','2','--fast',fast,'--run',native]
    wasm=Path('../oracle/wasm.js')
    content=inputs(source,providers,tests)
    graph=dict(**content,runner=sha(Path(__file__).read_bytes()),
               wasm=sha(wasm.read_bytes()),command=sha(json.dumps(cmd).encode()))
    if cache.exists() and rows.exists():
        last=json.loads(cache.read_text())
        if last['results']==sha(rows.read_bytes()):
            if last.get('graph')==graph:
                return last
            # These eight surveys predate --fast. Their original records and
            # pins stay intact. Compare the exact materialized K and vectors.
            old=json.loads(Path('oracle/recorded-graphs.json').read_text()).get(name)
            if old and old['inputs']==content and old['record']==sha(cache.read_bytes()):
                return last
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        folder=Path(tmp)
        shutil.copyfile(source,folder/source.name)
        shutil.copyfile(wasm,folder/'wasm.js')
        if 'types' in content: shutil.copyfile('../types.lsrk',folder/'types.lsrk')
        (folder/'providers').write_text(providers)
        (folder/'tests').write_text(tests)
        p=subprocess.run([*cmd,'--out',str(rows.resolve())],cwd=folder,env=env,capture_output=True,text=True)
        print(p.stdout[-900:],p.stderr[-400:],flush=True)
        if p.returncode not in [0,1] or 'seeded,' not in p.stdout: raise RuntimeError('fixture survey failed')
    with rows.open() as f: outcomes=list(csv.DictReader(f,delimiter='\t'))
    assert 0<len(outcomes)<=40
    data=dict(pin=env['K_PIN'],graph=graph,results=sha(rows.read_bytes()),seeded=len(outcomes),
              refused=sum(r['result']=='refused' for r in outcomes))
    cache.write_text(json.dumps(data,indent=2)+'\n')
    return data
