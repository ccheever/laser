"""Exercise the exact generated K tests on each independent source edit."""
import hashlib
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path


def trial():
    base=Path(os.environ['CANVAS_MUTATIONS'])
    file=os.environ['CANVAS_FILE']
    def body(path):
        return '\n'.join(s for s in path.read_text().splitlines() if not s.startswith('from "')).strip()
    original=body(base/file)
    text=(base/'tests.lsrk').read_text()
    assert text.count(original)==1
    Path('trial.lsrk').write_text(text.replace(original,body(Path(file))))
    for f in ('fields.lsrk','types.lsrk'):
        shutil.copy(base/f,f)
    proc=subprocess.run([os.environ['LASER'],'test','trial.lsrk','--json','--pilot-fuel','200000000'],
                        stdout=subprocess.PIPE)
    if proc.returncode:
        sys.exit(proc.returncode)
    data=json.loads(proc.stdout)
    assert data['ok'] and data['entries'][0]['status']=='complete' and data['passed']>0


def survey(names,limit):
    from check import work, native
    folder=work/'mutations'
    folder.mkdir(exist_ok=True)
    for f in ('fields.lsrk','types.lsrk','tests.lsrk'):
        shutil.copy(work/f,folder)
    env=dict(native,CANVAS_MUTATIONS=str(folder))
    assert Path('oracle/mutate.py').exists()
    for file in names:
        print(file,flush=True)
        shutil.copy(file,folder)
        src=folder/file.split('.')[0]
        src.mkdir(exist_ok=True)
        shutil.copy(file,src)
        shutil.copy('oracle/mutate.py',src)
        env['CANVAS_FILE']=file
        dest=folder/(file+'.tsv')
        args=['kmutate',file,'--root','.', '--max',str(limit),'--jobs','1','--seed','17',
              '--run','python3 -B mutate.py','--out',str(dest)]
        p=subprocess.run(args,env=env,cwd=src,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        print(p.stdout[-800:],flush=True)
        assert dest.exists(),p.returncode
        result=dict(compiler_pin=env['K_PIN'],file=file,sha256=hashlib.sha256(Path(file).read_bytes()).hexdigest(),
                    replay=hashlib.sha256((folder/'tests.lsrk').read_bytes()).hexdigest(),
                    limit=limit,exit=p.returncode,summary=p.stdout[-800:].replace(str(folder),'$MUTATIONS'),
                    rows=dest.read_text().replace(str(folder),'$MUTATIONS').splitlines())
        Path('oracle/'+file+'.json').write_text(json.dumps(result,indent=2)+'\n')


if __name__=='__main__':
    if os.environ.get('KMUTATE_ROOT'):
        trial()
    else:
        survey(sys.argv[2:],int(sys.argv[1]))
