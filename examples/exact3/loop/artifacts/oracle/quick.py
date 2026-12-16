"""Wasm comparison used as the first stage for each fault."""
from pathlib import Path
import os, shutil, subprocess, tempfile
from hashlib import sha256

def files():
    return [Path(f) for f in Path('order').read_text().splitlines()]

def fingerprint():
    h=sha256(subprocess.check_output([os.environ['LASER'],'--version']))
    for p in files()+sorted(Path('oracle').glob('*.txt'))+sorted(Path('vendor').rglob('*.lsrk'))+list(map(Path,['order','oracle/stage.py','oracle/vectors.jsonl','oracle/quick.py','oracle/wasm.js','oracle/regression.js','oracle/sweep.py','oracle/protocol.lsrk','oracle/mutations.py'])):
        h.update(str(p).encode()+b'\0'+sha256(p.read_bytes()).digest())
    return h.hexdigest()

def quick(source):
    with tempfile.TemporaryDirectory() as tmp:
        work=Path(tmp)
        from stage import stage_process
        stage_process(work)
        for f in Path('vendor/base').glob('*.lsrk'):
            shutil.copyfile(f,work/f.name)
        (work/'artifacts.lsrk').write_text(source)
        subprocess.run([os.environ['LASER'],'build','artifacts.lsrk','--target=wasm32','--dev','--lean','-o','fault.wasm'],cwd=work,check=True,stdout=subprocess.DEVNULL)
        return subprocess.run(['node','-',work/'fault.wasm'],input=Path('oracle/wasm.js').read_text()+Path('oracle/regression.js').read_text(),capture_output=True,text=True,timeout=15)

if __name__=='__main__':
    p=quick('\n'.join(f.read_text() for f in files()))
    if p.returncode: print(p.stderr[:1000])
    raise SystemExit(p.returncode)
