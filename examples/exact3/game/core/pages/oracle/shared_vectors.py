"""Cross-check the four shared joins against the lead's committed Rust observations."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess

core = Path(__file__).resolve().parents[2]
base = core/'oracle/base'
run = subprocess.run
with open('seams-build.log','w') as log:
    run([os.environ['LASER'],'build','seams.lsrk','--lean','--release','--target=native64',
         '--static-lib','libseams.a','--emit-abi','seams-abi'],stdout=log,check=True)
records={}
for name in ('blockbind','pagehash','tickets','ordkeys'):
    files=[base/(name+'-input.txt'),base/(name+'.txt'),base/(name+'_client.rs'),
           core/'shared'/(name+'_test.lsrk')]
    shutil.copyfile(files[0],files[0].name)
    expected=files[1].read_bytes()
    assert expected
    prefix=name.upper()
    env=dict(os.environ)
    env[prefix+'_ABI']=str(Path('seams-abi/seams.rs').resolve())
    run(['rustc','--edition','2021','-O','-C','overflow-checks=yes',files[2],'-Lnative=.',
         '-lstatic=seams','-o',name+'-client'],env=env,check=True)
    for fault in ('','skip','replace'):
        env['GC_'+prefix+'_CONTROL']=fault
        got=run(['./'+name+'-client'],env=env,stdout=subprocess.PIPE,check=True).stdout
        assert (got==expected)==(fault==''),(name,fault)
    shutil.copyfile('seams.wasm',name+'.wasm')
    shutil.copyfile(files[3],files[3].name)
    count=len(expected.splitlines())
    log=run(['node',core/'shared/wasm.mjs',name],check=True,stdout=subprocess.PIPE,text=True).stdout
    assert f'Wasm matched {count} Rust {name} observations' in log,log
    records[name]=dict(observations=count,targets=['native64','wasm32'],native_refused=['skip','replace'],
                       inputs={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in files})
    print(name,count,'matched on both targets, skip and replacement refused',flush=True)
Path('shared-vectors.json').write_text(json.dumps(records,indent=2)+'\n')
