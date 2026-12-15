"""One reproducible kmutate sample per production module."""
import os,sys,subprocess,csv
from pathlib import Path
src=Path(__file__).resolve().parents[1]
work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'warning_layout'/'sample'
work.mkdir(exist_ok=True,parents=True)
os.environ.update(TMPDIR=str(work),WL_LOWER=str(src.parent))
prefix='. "$WL_SHELL_ENV" && ' if os.environ.get('WL_SHELL_ENV') else ''
targets={'tree':'1','access':'3 14 15 16','line_height':'1','width':'2','text_width':'7','container':'3',
         'fixed_beside':'5','scroll_bound':'4','geometry':'6','rows':'8','own_list':'8',
         'transform':'11','transform_drag':'12 16','dispatch':'1 2 3 4 5 6 7 8 11 12 13 14 15 16','reads':'11'}
survivors=[]
for f in sys.argv[1:] or sorted(p.stem for p in src.glob('*.lsrk')):
    op=targets[f]
    os.environ['WL_TRIAL']='trial_'+f
    seed='42' if f=='container' else '1116'
    path=work/(f+'.tsv')
    path.unlink(missing_ok=True)
    cmd=['kmutate',f+'.lsrk','--root','.', '--max','1','--seed',seed,'--out',str(path),
         '--run',prefix+'python3 -B oracle/check.py sample '+op]
    p=subprocess.run(cmd,cwd=src,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    if not path.exists():sys.exit(p.stdout[-1000:])
    print(path.read_text().strip(),flush=True)
    with path.open() as report:
        trial,=csv.DictReader(report,delimiter='\t')
    if trial['result']!='refused': survivors.append(f)
if survivors:sys.exit('Survivors: '+', '.join(survivors))
