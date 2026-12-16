"""Cache only a sweep bound to the exact program, cases, command and compiler."""
from pathlib import Path
import json,os,shutil,subprocess,hashlib
here=Path(__file__).parent
group=here.parent
def sweep(work,source,tests,compiler,update):
    stage=work/'sweep'
    stage.mkdir()
    files=(group/'sources.txt').read_text().splitlines()
    body='\n'.join((group/f).read_text() for f in files)
    assert source.endswith(body)
    (stage/'prefix').write_text(source[:-len(body)])
    (stage/'tests').write_text(tests)
    shutil.copyfile(work/'types.lsrk',stage/'types.lsrk')
    shutil.copyfile(here/'mutant.py',stage/'mutant.py')
    shutil.copyfile(here/'wasm.js',stage/'wasm.js')
    for f in [*files,'sources.txt']: shutil.copyfile(group/f,stage/f)
    version=hashlib.sha256(json.dumps(compiler,sort_keys=True).encode())
    for f in sorted(stage.iterdir())+[Path(__file__),here/'vectors.tsv']:
        version.update(f.read_bytes())
    stamp=version.hexdigest()
    archive=here/'sweep.json'
    if archive.exists():
        saved=json.loads(archive.read_text())
        if saved['sha256']==stamp:
            return saved
    results={}
    for f in files:
        out=work/(f+'.tsv')
        cmd='if [ -f "$LANE_ROOT/lane-env.sh" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B mutant.py'
        call=['kmutate',f,'--root','.', '--max','40','--jobs','2','--run',cmd,'--out',out]
        p=subprocess.run(call,cwd=stage,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        print(f,p.returncode,p.stdout[-400:],flush=True)
        if not out.exists() or p.returncode not in (0,1): raise RuntimeError(p.stdout)
        results[f]=out.read_text().splitlines()
    saved=dict(sha256=stamp,results=results)
    if update: archive.write_text(json.dumps(saved,indent=2)+'\n')
    return saved
