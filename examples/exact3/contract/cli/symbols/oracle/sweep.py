import hashlib,json,os,re,shutil,subprocess
from pathlib import Path

def sweep(work,src,report):
    stage=work/'faults'
    stage.mkdir(exist_ok=True)
    order=Path('order').read_text().split()
    for p in [Path('order'),Path('oracle/wasm.js'),Path('oracle/fault.py'),Path('../shared.lsrk'),
              *Path('vendor/base').glob('*.lsrk'),*map(Path,order),work/'cases.json']:
        shutil.copyfile(p,stage/p.name)
    deps=src[len('\n'.join(Path(f).read_text() for f in order))+1:]
    (stage/'deps.txt').write_text(deps)
    exports=re.findall(r'@export_abi\s+pub fn (cli_\w+)',src)
    (stage/'exports').write_text('\n'.join(exports))
    for name in ('symbols.lsrk','symbols.wasm'):
        (stage/name).unlink(missing_ok=True)
    paths=sorted(f for f in stage.iterdir() if f.is_file())
    digest=hashlib.sha256(os.environ['K_PIN'].encode())
    for p in paths:
        digest.update(p.name.encode()+b'\0'+hashlib.sha256(p.read_bytes()).digest())
    # The six original sweeps included their launcher's hash in addition to
    # all tested artifacts. Verify that archived fingerprint when replaying.
    original=json.loads(Path('oracle/mutations/original.json').read_text())
    digest.update(b'sweep.py\0')
    previous=digest.copy()
    previous.update(bytes.fromhex(original['driver']))
    digest.update(hashlib.sha256(Path(__file__).read_bytes()).digest())
    pin=digest.hexdigest()
    Path('oracle/mutations').mkdir(exist_ok=True)
    for name in order:
        dest=Path('oracle/mutations')/(name+'.tsv')
        key=dest.with_suffix('.json')
        cmd=['kmutate',name,'--root','.','--max','40','--jobs','2','--run','python3 fault.py','--out','results.tsv']
        old=json.loads(key.read_text()) if key.exists() and dest.exists() else []
        result=hashlib.sha256(dest.read_bytes()).hexdigest() if dest.exists() else None
        archived=original['compiler']==os.environ['K_PIN'] and old==[previous.hexdigest(),result]
        if not archived:
            cmd[cmd.index('--run'):cmd.index('--out')]=['--fast','python3 fault.py','--run','node wasm.js']
        if not archived and old!=[pin,result]:
            print(*cmd,flush=True)
            proc=subprocess.run(cmd,cwd=stage,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            print(proc.stdout[-1400:],flush=True)
            if not (stage/'results.tsv').is_file(): raise RuntimeError(proc.stdout)
            (stage/'results.tsv').replace(dest)
            key.write_text(json.dumps([pin,hashlib.sha256(dest.read_bytes()).hexdigest()])+'\n')
        data=dest.read_text().splitlines()
        report['rungs']['2'].append(dict(command=' '.join(cmd),digest=previous.hexdigest() if archived else pin,compiler=os.environ['K_PIN'],results=len(data)-1,survivors=sum('SURVIVED' in s for s in data)))
