"""Four reproducible kmutate samples per production module."""
import os,sys,subprocess,csv
from pathlib import Path
src=Path(__file__).resolve().parents[1]
work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'cl_diagnostics'/'sample'
work.mkdir(exist_ok=True,parents=True)
os.environ.update(TMPDIR=str(work),CD_LOWER=str(src.parent))
if 'LANE_ROOT' in os.environ:os.environ['CD_SHELL_ENV']=os.environ['LANE_ROOT']+'/lane-env.sh'
prefix='. "$CD_SHELL_ENV" && ' if os.environ.get('CD_SHELL_ENV') else ''
def key(row):
    return tuple(row[k] for k in ('file','line','was','became'))
with (src/'mutation-survivors.tsv').open() as report:
    equivalents={key(row) for row in csv.DictReader(report,delimiter='\t') if row['reason'].strip()}
survivors=[]
all_trials=[]
for f in sys.argv[1:] or sorted(p.stem for p in src.glob('*.lsrk')):
    assert f in {p.stem for p in src.glob('*.lsrk')}
    os.environ['CD_TRIAL']='trial_'+f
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
    all_trials.extend(trials)
    for trial in trials:
        if trial['result']=='refused':continue
        if trial['result']=='SURVIVED' and key(trial) in equivalents:continue
        survivors.append(f+':'+trial['line'])
if survivors:sys.exit('Survivors: '+', '.join(survivors))

if not sys.argv[1:]:
    with (src/'oracle/kmutate.tsv').open('w') as f:
        cols=['compiler','seed','file','line','class','was','became','result','source']
        writer=csv.DictWriter(f,fieldnames=cols,delimiter='\t',lineterminator='\n',extrasaction='ignore')
        writer.writeheader()
        for row in all_trials:writer.writerow(dict(row,compiler=os.environ['K_PIN'],seed=seed))
