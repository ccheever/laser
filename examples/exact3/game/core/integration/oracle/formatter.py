from pathlib import Path
import json
import os
import shutil
import subprocess
import sys
from replay import literal
from acceptance import verify, wasm
from adapter.overlay import adapter
from faults import sweep

folder=Path('oracle/debug')


def prepare(work,core,flags,iterations):
    d=work/'debug'
    d.mkdir(exist_ok=True)
    (d/'adapter.rs').write_text(adapter())
    shutil.copyfile(folder/'format.rs',d/'format.rs')
    subprocess.run([*flags,'-Lnative=..','format.rs'],cwd=d,check=True,
                   env=dict(os.environ,GC_ROOT_ABI=str(work/'abi/integration.rs')))
    raw=subprocess.check_output(['./format',str(iterations)],cwd=d,text=True)
    vectors,summary=raw.rsplit('iterations ',1)
    assert int(summary)==iterations
    (d/'vectors.tsv').write_text(vectors)
    sys.path.insert(0,str(core/'oracle'))
    from imports import provider
    (d/'rows.lsrk').write_text(provider(['GcTick','GcPlayer']))
    (d/'prelude').write_text('')
    for name in ['engine.lsrk','debug.lsrk']:
        shutil.copyfile('debug.lsrk',d/name)
    tests=[(folder/'client.lsrk').read_text()]
    for i,line in enumerate(vectors.splitlines()):
        word,player,flags,width,align,fill,expected=line.split()
        tests.append(f'pub fn test_gc_integration_format_{i}() -> bool:\n'
                     f'\treturn check_format(word: {word}, player: {player}, flags: {flags}, width: {width}, '
                     f'align: {align}, fill: {literal(bytes.fromhex(fill))}, expected: {literal(bytes.fromhex(expected))})\n')
    (d/'client.lsrk').write_text('\n'.join(tests))
    return d,len(tests)-1,int(summary)


def run(work,core,flags,laser,pin):
    d,count,n=prepare(work,core,flags,4096)
    assert (d/'vectors.tsv').read_bytes()==(folder/'vectors.tsv').read_bytes()
    test=['test','client.lsrk','--json']
    r=json.loads(subprocess.check_output([laser,*test],cwd=d))
    assert r['ok'] and r['test_report_version']==2 and r['passed']==count
    assert [(x['path'],x['status']) for x in r['entries']]==[('client.lsrk','complete')]
    return dict(passed=count,words=n,lean=verify(d,laser,'client.lsrk'),wasm=wasm(d,laser,'client',count),
                commands=['./format '+str(n),'laser test client.lsrk --json','laser verify client.lsrk --lean --target=TARGET --json',
                          'laser build client.lsrk --lean --release --target=wasm32 -o client.wasm','node wasm.mjs client'],
                sweep=sweep(d,folder,'debug.lsrk',pin,test))
