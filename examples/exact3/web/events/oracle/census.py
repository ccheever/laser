from peers import tested
"""Join the declared provider and consume its actual decisions at two sites."""
import os,json,shutil,runpy,hashlib
from pathlib import Path

def join_sources(*parts):
    # Windows and the policy reader both need the shared number writers.
    lines='\n'.join(parts).splitlines()
    imports={}
    rest=[]
    for line in lines:
        if line.startswith('from "'):
            module,names=line.split(' import ')
            imports.setdefault(module,set()).update(s.strip() for s in names.split(','))
        else:rest.append(line)
    head=[module+' import '+', '.join(sorted(names)) for module,names in imports.items()]
    return '\n'.join(head+rest)

def consumer(work,run,body):
    # Keep sibling helper names out of the event driver's import path.
    runpy.run_path('../census/oracle/stage.py')['stage_records'](work)
    order=Path('../census/order').read_text().split()
    provider='\n'.join((Path('../census')/part).read_text() for part in order)
    src=work/'eventconsumer.lsrk'
    src.write_text(join_sources(provider,body)+'\n'+Path('oracle/census.lsrk').read_text())
    laser=os.environ['LASER']
    result=tested(json.loads(run(laser,'test',src,'--json','--native-timeout-ms','3600000','--pilot-fuel','200000000')),src)
    assert result['ok'] and result['passed']==2
    wasm=work/'eventconsumer.wasm'
    run(laser,'build',src,'--lean','--release','--target=wasm32','-o',wasm)
    n=int(run('node','oracle/wasm.mjs',wasm))
    assert n==result['passed']
    return dict(result,wasm=n,census_sha256=hashlib.sha256(provider.encode()).hexdigest())
