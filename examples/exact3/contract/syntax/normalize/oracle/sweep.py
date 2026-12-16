"""Fingerprint all sweep inputs. Run only stale samples in a scratch copy."""
from pathlib import Path
import csv,hashlib,json,os,shutil,struct,subprocess,sys
group=Path(os.environ['group'])
root=Path(os.environ['here'])
def sha(data):
    return hashlib.sha256(data).hexdigest()
def signature():
    files=[*group.joinpath('../vendor/base').rglob('*'),group/'sources.txt']
    files+= [group/'oracle'/p for p in ['focus.py','limits.py','abort.lsrk','replay.c','mutate.sh','sweep.py','replay.py','vectors.xz','hashes.txt','boundaries.py']]
    files+= [group.parent/p for p in ['shared.lsrk','tree/schema.lsrk','tree/store.lsrk','tree/vnext.lsrk','walk/walk.lsrk']]
    files+= [group/f for f in (group/'sources.txt').read_text().split()]
    inputs={str(p.resolve().relative_to(group.parent.resolve())):sha(p.read_bytes()) for p in files if p.is_file()}
    for name in ('norm.lsrk','limits.lsrk','loans.bin','fast.bin'):
        inputs['scratch/'+name]=sha((root/name).read_bytes())
    return dict(compiler=os.environ['K_PIN'],sha256=inputs)
def sample():
    # Keep the first fixtures, every changed answer and all additional cases.
    # An agreeing mutant then replays the full corpus, including no-op cases.
    with (root/'loans.bin').open('rb') as src,(root/'fast.bin').open('wb') as dst:
        i=0
        while raw:=src.read(4):
            n,=struct.unpack('<I',raw)
            b=src.read(n)
            assert len(b)==n
            i+=1
            if i<=200 or b[8:28]!=b[28:48] or b[48:(n+48)//2]!=b[(n+48)//2:]:
                dst.write(raw+b)
def run(names):
    sample()
    identity=signature()
    versions=group/'oracle'/'sweep.json'
    cached=json.loads(versions.read_text()) if versions.exists() else {}
    if cached.get('identity')!=identity:
        cached={}
    out=root/'mutations'
    out.mkdir(exist_ok=True)
    src=root/'mutant-src'
    (src/'oracle').mkdir(parents=True,exist_ok=True)
    for f in [*(group/'sources.txt').read_text().split(),'sources.txt','oracle/focus.py','oracle/mutate.sh','oracle/replay.c']:
        shutil.copyfile(group/f,src/f)
    files={}
    for name in names:
        path=out/(name+'.tsv')
        if name in cached.get('files',{}):
            path.write_text(cached['files'][name])
            print('verified sample',name,flush=True)
        else:
            result=subprocess.run(['kmutate',name,'--root','.', '--jobs','2','--max','40','--seed','41',
                '--fast','bash oracle/mutate.sh fast','--run','bash oracle/mutate.sh full','--out',path],cwd=src)
            assert result.returncode in (0,1) and path.is_file(),name
        files[name]=path.read_text()
        (root/'sweep.json').write_text(json.dumps(dict(identity=identity,files=files),sort_keys=True,indent=2)+'\n')
    if not sys.argv[1:]:
        if cached.get('boundaries'):
            (root/'boundaries.json').write_text(json.dumps(cached['boundaries']))
            print('verified boundary fault sample')
        else:
            subprocess.run([sys.executable,'-B',group/'oracle/boundaries.py'],cwd=root,check=True)
        (root/'sweep.json').write_text(json.dumps(dict(identity=identity,files=files,boundaries=json.loads((root/'boundaries.json').read_text())),sort_keys=True,indent=2)+'\n')
if __name__=='__main__':
    run(sys.argv[1:] or (group/'sources.txt').read_text().split())
