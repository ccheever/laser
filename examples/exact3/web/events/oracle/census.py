from peers import tested
"""Join the declared provider and consume its actual decisions at two sites."""
import os,json,runpy,hashlib,inspect,re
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

def provider_files():
    base=Path('../census')
    return [base/'oracle/stage.py',base/'order',*(base/part for part in (base/'order').read_text().split())]

def consumer(work,run,body):
    # Isolate the provider's records and JSON imports from the event module.
    # Use the production sources in published order, without the Rust bridge.
    stage,_,*sources=provider_files()
    provider='\n'.join(p.read_text() for p in sources)
    stage_records=runpy.run_path(str(stage))['stage_records']
    assert tuple(inspect.signature(stage_records).parameters)==('work','program')
    stage_records(work,provider)
    # records_source inlines the snapshot's JSON writer. Laser exports
    # public functions even across modules. Use one copy for both clients.
    names=work/'names.lsrk'
    quote=re.search(r'(?m)^pub fn base_quote\(.*(?:\n\t.*)+',(work/'json.lsrk').read_text())[0]
    assert names.read_text().count(quote)==1
    names.write_text('from "json.lsrk" import base_quote\n'+names.read_text().replace(quote,''))
    provider='from "json.lsrk" import base_quote\n'+provider.replace(', base_quote,',',')
    (work/'eventprovider.lsrk').write_text(provider)
    signatures = [
        'web_census_repeated(edges: Slice[u8], parent,arm: u32) -> i32',
        'web_census_take(ok: bool, value,placeholder: u32) -> u32',
        'web_census_expression(action,command: bool, index: u32, first_only: bool) -> u32',
    ]
    for signature in signatures:
        assert 'pub fn '+signature+':' in provider,signature
    api=[sig.split('(')[0] for sig in signatures]
    src=work/'eventconsumer.lsrk'
    src.write_text('from "eventprovider.lsrk" import '+', '.join(api)+'\n'+body+'\n'+Path('oracle/census.lsrk').read_text())
    laser=os.environ['LASER']
    result=tested(json.loads(run(laser,'test',src,'--json','--native-timeout-ms','3600000','--pilot-fuel','200000000')),src)
    assert result['ok'] and result['passed']==2
    wasm=work/'eventconsumer.wasm'
    run(laser,'build',src,'--lean','--release','--target=wasm32','-o',wasm)
    n=int(run('node','oracle/wasm.mjs',wasm))
    assert n==result['passed']
    dependencies={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in
                  (stage,names,work/'plan.lsrk',work/'dg_owner.lsrk')}
    return dict(result,wasm=n,imports=signatures,dependencies=dependencies,
                census_sha256=hashlib.sha256(provider.encode()).hexdigest())
