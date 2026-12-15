"""Four reproducible kmutate samples per production module."""
import os,sys,subprocess,csv
from pathlib import Path
src=Path(__file__).resolve().parents[1]
work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'warning_layout'/'sample'
work.mkdir(exist_ok=True,parents=True)
os.environ.update(TMPDIR=str(work),WL_LOWER=str(src.parent))
prefix='. "$WL_SHELL_ENV" && ' if os.environ.get('WL_SHELL_ENV') else ''
survivors=[]
for f in sys.argv[1:] or sorted(p.stem for p in src.glob('*.lsrk')):
    assert f in {p.stem for p in src.glob('*.lsrk')}
    os.environ['WL_TRIAL']='trial_'+f
    seed='2401'
    path=work/(f+'.tsv')
    path.unlink(missing_ok=True)
    cmd=['kmutate',f+'.lsrk','--root','.', '--max','4','--seed',seed,'--out',str(path),
         '--run',prefix+'python3 -B oracle/check.py probe']
    p=subprocess.run(cmd,cwd=src,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    if not path.exists():sys.exit(p.stdout[-1000:])
    print(path.read_text().strip(),flush=True)
    with path.open() as report:
        trials=list(csv.DictReader(report,delimiter='\t'))
    assert trials
    for trial in trials:
        if trial['result']!='refused':survivors.append(f+':'+trial['line'])
if survivors:sys.exit('Survivors: '+', '.join(survivors))
