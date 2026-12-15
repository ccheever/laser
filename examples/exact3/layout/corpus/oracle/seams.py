"""Exercise the published sibling modules through the actual import graph."""
from collections import defaultdict
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import sys
from check import COMMANDS, LASER, OUT, build, run, test, wasm

def modules():
    return sorted(Path('shared').glob('*.lsrk'))

def check():
    args=sys.argv[1:]
    replay=args[:1]==['replay']
    sources=[Path('shared.lsrk'), *modules()]
    # Exact sibling sources already linked into the group library.
    sources.extend([Path('engine/engine.lsrk'), Path('generator/vendor/base/table.lsrk')])
    hashes={}
    for source in sources:
        shutil.copyfile(source,OUT/source.name)
        hashes[str(source)]=hashlib.sha256(source.read_bytes()).hexdigest()
    imports=defaultdict(set)
    tests=[]
    for p in sorted(Path('shared/tests').glob('*.lsrk')):
        if replay and len(args)>1 and p.stem not in args[1:]: continue
        for line in p.read_text().splitlines():
            if line.startswith('from '):
                module,names=line.split(' import ')
                imports[module].update(names.split(', '))
            else:
                tests.append(line)
    src='\n'.join(k+' import '+', '.join(sorted(v)) for k,v in sorted(imports.items()))+'\n'+'\n'.join(tests)+'\n'
    n=src.count('pub fn test_lc_')
    assert n
    report=dict(compiler_pin=os.environ['K_PIN'],exact3_pin=os.environ['EXACT3_PIN'],
                compiler_sha256=hashlib.sha256(Path(LASER).read_bytes()).hexdigest(),
                host=platform.platform(),sources=hashes,commands=COMMANDS,replay=test(src,n))
    if replay: return
    file=OUT/'consumer.lsrk'
    file.write_text(src.replace('pub fn test_lc_', '@export_abi\npub fn test_lc_'))
    report['native']=build(file,'--static-lib',OUT/'libconsumer.a')
    report['wasm32']=wasm(file)
    report['wasm_tests']=int(run('node','oracle/wasm.js',file.with_suffix('.wasm')))
    assert report['wasm_tests']==n
    Path('shared/evidence.json').write_text(json.dumps(report,indent=2)+'\n')
    print('Sibling imports',len(hashes),'files,',n,'cases per target',flush=True)

if __name__=='__main__':
    check()
