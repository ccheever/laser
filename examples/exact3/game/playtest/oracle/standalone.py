"""Build both library targets with only committed K and the pinned tools."""
from library import joined, verify_vendor
from pathlib import Path
import hashlib
import json
import os
import subprocess

work=Path(os.environ["WORK"]).resolve()
print(work,flush=True)
src=work/'pt.lsrk'
src.write_text(joined())
laser=os.environ['LASER']
evidence=dict(compiler=os.environ.get('K_PIN') or os.environ['LASER_PIN'],
              binary_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
              library_sha256=hashlib.sha256(src.read_bytes()).hexdigest(),
              rust_tree='RUST_TREE' in os.environ, commands=[])
evidence["vendor"]=verify_vendor()
for args in (['--static-lib',work/'libpt.a','--emit-abi',work/'abi'],
             ['--target=wasm32','-o',work/'pt.wasm']):
    cmd=[laser,'build',str(src),'--release','--lean']+list(map(str,args))
    proc=subprocess.run(cmd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    evidence['commands'].append(dict(cmd=' '.join(cmd).replace(laser,'$LASER').replace(str(work),'$WORK'),status=proc.returncode))
    if proc.returncode:
        print(proc.stdout)
        proc.check_returncode()
assert (work/'libpt.a').stat().st_size>0
assert (work/'pt.wasm').read_bytes()[:4]==b'\0asm'
print(json.dumps(evidence),flush=True)
(work/'standalone.json').write_text(json.dumps(evidence,indent=2)+'\n')
