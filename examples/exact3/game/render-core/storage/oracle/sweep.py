"""Run each fault against the transitive subset of the recorded K replay."""
from pathlib import Path
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile

def functions(text):
    return {m[1]:m[0] for m in re.finditer(
        r'^(?:@export_abi\n)?(?:pub )?fn (\w+)\([^\n]*\n(?:\t[^\n]*\n|\n)*',text,re.M)}

def affected(text, changed):
    parts=functions(text)
    deps={k:set(re.findall(r'\b(\w+)\(',body)) & parts.keys() for k,body in parts.items()}
    active=set(changed)
    while True:
        extra={k for k,calls in deps.items() if active & calls}-active
        if not extra: break
        active.update(extra)
    needed={k for k in active if k.startswith('test_rc_')}
    assert needed, changed
    while True:
        extra=set().union(*(deps[k] for k in needed))-needed
        if not extra: break
        needed.update(extra)
    declarations=re.sub(r'^(?:@export_abi\n)?(?:pub )?fn \w+\([^\n]*\n(?:\t[^\n]*\n|\n)*','',text,flags=re.M)
    return declarations+'\n'+'\n'.join(body for k,body in parts.items() if k in needed)

def prepare(work, name, dst):
    body=Path(name).read_text()
    original=re.sub(r'^from .*','',body,flags=re.M)
    src=(work/'tests.lsrk').read_text()
    assert src.count(original)==1,name
    (dst/'before').write_text(src.split(original)[0])
    (dst/'after').write_text(src.split(original)[1])
    shutil.copy(name,dst)
    shutil.copy('oracle/wasm.js',dst)
    shutil.copy(__file__,dst)
    return hashlib.sha256((affected(src,functions(body))+body+Path(__file__).read_text()+
        Path('oracle/wasm.js').read_text()+os.environ['STORAGE_PIN']).encode()).hexdigest()

def fault(name):
    body=re.sub(r'^from .*','',Path(name).read_text(),flags=re.M)
    src=Path('before').read_text()+body+Path('after').read_text()
    subset=affected(src, functions(body))
    Path('tests.lsrk').write_text(subset)
    subprocess.run([os.environ['LASER'],'build','tests.lsrk','--release','--lean','--target=wasm32','-o','tests.wasm'],check=True)
    subprocess.run(['node','wasm.js','subset'],check=True)

def sweep(work,names):
    for name in names:
        with tempfile.TemporaryDirectory(dir=work) as d:
            dst=Path(d)
            digest=prepare(work,name,dst)
            cmd='python3 sweep.py fault '+name
            if os.environ.get('LANE_ROOT'):
                cmd='. "$LANE_ROOT/lane-env.sh" && '+cmd
            print(name,digest,flush=True)
            out=work/(name+'.tsv')
            p=subprocess.run(['kmutate',dst/name,'--root',dst,'--max','40','--jobs','2','--run',cmd,'--out',out])
            assert out.exists(),p
            (work/(name+'.hash')).write_text(digest+'\n')

if __name__=='__main__':
    if sys.argv[1]=='fault': fault(sys.argv[2])
    else: sweep(Path(sys.argv[1]),sys.argv[2:] or Path('sources.order').read_text().split())
