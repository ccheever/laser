"""Bound the shared-machine sweep and key it to the exact replay image."""
from pathlib import Path
import subprocess, sys, os, json, hashlib, shutil, re

def identity(folder,pin):
    h=hashlib.sha256(pin.encode())
    for f in sorted(folder.iterdir()):
        if f.is_file():
            h.update(f.name.encode())
            h.update(f.read_bytes())
    return h.hexdigest()

def sweep(root,work,src,tests,pin,settings,refresh):
    folder=work/'survey'
    folder.mkdir(exist_ok=True)
    local=[p for p in (root/'order').read_text().splitlines() if not p.startswith('vendor/')]
    body=src
    for name in local:
        data=(root/name).read_text()
        body=body.replace(re.sub(r'^from .*$','',data,flags=re.M),'')
        shutil.copyfile(root/name,folder/name)
    (folder/'deps').write_text(body)
    (folder/'tests').write_text(tests)
    (folder/'order').write_text('\n'.join(local))
    shutil.copyfile(work/'types.lsrk',folder/'types.lsrk')
    for f in ['wasm.js','sweep.py']:
        shutil.copyfile(root/'oracle'/f,folder/f)
    key=identity(folder,pin)
    record=root/'mutations.json'
    if record.exists() and not refresh:
        data=json.loads(record.read_text())
        if key==data['identity']: return data
    results={}
    for name in local:
        dst=work/(name+'.tsv')
        cmd=['kmutate',name,'--root','.', '--run','python3 -B sweep.py', '--max','3','--jobs','2','--timeout','600','--out',str(dst)]
        print(' '.join(cmd),flush=True)
        p=subprocess.run(cmd,cwd=folder,env=settings,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        print(p.stdout[-700:],flush=True)
        if not dst.exists() or p.returncode not in (0,1): raise RuntimeError(name)
        results[name]=dict(log=p.stdout[-600:].replace(str(work),'$WORK'),report=dst.read_text())
        (work/'sweep.json').write_text(json.dumps(results,indent=2))
    data=dict(identity=key,pin=pin,command='kmutate FILE --root . --run "python3 -B sweep.py" --max 3 --jobs 2 --timeout 600 --out FILE.tsv',results=results)
    record.write_text(json.dumps(data,indent=2)+'\n')
    return data

if __name__=='__main__':
    src=Path('deps').read_text()
    for name in Path('order').read_text().splitlines():
        src+='\n'+re.sub(r'^from .*$','',Path(name).read_text(),flags=re.M)
    cases=Path('tests').read_text()
    (Path('trial.lsrk')).write_text(src+'\n'+cases.replace('pub fn test_origin_','@export_abi\npub fn test_origin_'))
    build=[os.environ['LASER'],'build','trial.lsrk','--target=wasm32','--release','--lean','-o','trial.wasm']
    if subprocess.call(build): sys.exit(1)
    sys.exit(subprocess.call(['node','wasm.js','trial.wasm',str(cases.count('pub fn test_origin_'))]))
