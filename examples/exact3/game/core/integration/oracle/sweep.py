"""Only the original number and shader replay. Debug has its own vectors."""
from pathlib import Path
import hashlib
import json
import subprocess


def inputs(root):
    # Use just the sources read by the recorded command. A separate
    # fixture's new helper must not invalidate the number and shader run.
    files = [*root.iterdir(), *Path('vendor/math').rglob('*'),
             Path('oracle/numbers.tsv'),Path('oracle/track.wgsl'),Path('oracle/replay.py')]
    return {f.name:hashlib.sha256(f.read_bytes()).hexdigest() for f in files if f.is_file()}


def sweep(work, pin, prelude, tests):
    root = work/'sweep'
    root.mkdir()
    names = [name for name in Path('join').read_text().splitlines() if name!='debug.lsrk']
    for name in names:
        (root/name).write_bytes(Path(name).read_bytes())
    (root/'prelude').write_text(prelude)
    (root/'tests').write_text(tests)
    cat = 'cat prelude ' + ' '.join(names) + ' tests > replay.lsrk && '
    cmd = cat + '"$LASER" test replay.lsrk --json'
    checked = inputs(root)
    old = json.loads(Path('oracle/sweep.json').read_text())
    if old['inputs']==checked and old['pin']==pin and old['command']==cmd:
        return old
    (root/'wasm.mjs').write_bytes(Path('oracle/wasm.mjs').read_bytes())
    fast = cat + '"$LASER" build replay.lsrk --lean --release --target=wasm32 -o replay.wasm && node wasm.mjs replay'
    receipt = dict(inputs=checked,pin=pin,command=cmd,fast=fast,files={})
    for name in names:
        out=work/(name+'.tsv')
        args=['kmutate',name,'--root','.','--max','40','--jobs','2','--fast',fast,'--run',cmd,'--out',str(out)]
        proc=subprocess.run(args,cwd=root,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        print(name,proc.returncode,proc.stdout[-500:],flush=True)
        assert proc.returncode==0 and ' SURVIVED ' not in proc.stdout
        receipt['files'][name],=[s for s in proc.stdout.splitlines() if ' seeded, ' in s]
    (work/'sweep.json').write_text(json.dumps(receipt,indent=2)+'\n')
    return receipt
