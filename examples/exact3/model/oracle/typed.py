"""Mutate private row operations against the same tests as the clean control."""
import os
from pathlib import Path
import subprocess

root=Path(os.environ['S'])
text=(root/'control/model.lsrk').read_text()
for name,old,new in [
    ('read publication','head: 46, key: m[p+1], value: m[p+2]', 'head: 46, key: m[p+1], value: 0'),
    ('preflight','if room==0: return 1','if room==0: return 0'),
    ('slot agreement','left: 52, right: 53): m[54]=1','left: 52, right: 53): m[54]=0'),
    ('typed adoption','m[MODEL_TYPED_IMAGE]=m[typed+8]','m[MODEL_TYPED_IMAGE]=0'),
]:
    assert text.count(old)==1,old
    source=root/'typed-mutant.lsrk'
    source.write_text(text.replace(old,new))
    out=source.with_suffix('.wasm')
    subprocess.run([os.environ['LASER'],'build',source,'--dev','--target=wasm32',
                    '--lean','-o',out],stdout=subprocess.DEVNULL,check=True)
    p=subprocess.run(['node','oracle/guard.js',out],capture_output=True,text=True)
    assert p.returncode==1 and 'ERR_ASSERTION' in p.stderr,(name,p.stderr[:300])
    print('refused',name,flush=True)
