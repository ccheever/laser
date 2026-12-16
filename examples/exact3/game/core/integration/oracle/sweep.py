from pathlib import Path
import hashlib
import json
import os
import subprocess


def sweep(work, pin, prelude, tests):
    root = work/'sweep'
    root.mkdir()
    names = Path('join').read_text().splitlines()
    for name in names:
        (root/name).write_bytes(Path(name).read_bytes())
    (root/'prelude').write_text(prelude)
    (root/'tests').write_text(tests)
    cmd = 'cat prelude ' + ' '.join(names) + ' tests > replay.lsrk && "$LASER" test replay.lsrk --json'
    key = hashlib.sha256((pin+cmd).encode())
    for path in sorted([*root.iterdir(),Path(__file__),*Path('vendor').rglob('*'),*Path('oracle').glob('*.tsv'),
                        *Path('oracle').glob('*.wgsl'),Path('oracle/replay.py')]):
        if path.is_file():
            key.update(path.read_bytes())
    cache = Path('oracle/sweep.json')
    if cache.exists():
        receipt = json.loads(cache.read_text())
        if receipt['hash'] == key.hexdigest():
            return receipt
    receipt = dict(hash=key.hexdigest(),pin=pin,command=cmd,files={})
    for name in names:
        out=work/(name+'.tsv')
        args=['kmutate',name,'--root','.','--max','40','--jobs','2','--run',cmd,'--out',str(out)]
        proc=subprocess.run(args,cwd=root,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        print(name,proc.returncode,proc.stdout[-500:],flush=True)
        if out.exists():
            print(out.read_text()[:500],flush=True)
        assert proc.returncode==0
        receipt['files'][name]=proc.stdout.splitlines()[-1]
    (work/'sweep.json').write_text(json.dumps(receipt,indent=2)+'\n')
    return receipt
