"""Run focused mutation checks against the committed Rust vectors."""
import csv,os,shlex,subprocess,sys
from pathlib import Path
dest=Path(os.environ['S'])/'audit'
dest.mkdir(exist_ok=True)
files=sys.argv[1:] or sorted(str(p) for p in Path('.').glob('*.lsrk') if p.name!='types.lsrk')
total=[]
for name in files:
    out=dest/(name+'.tsv')
    out.unlink(missing_ok=True)
    cmd='python3 oracle/faults.py '+shlex.quote(name)
    if os.environ.get('LANE_ROOT'):
        cmd='. "$LANE_ROOT/lane-env.sh" && '+cmd
    args=['kmutate',name,'--root','.','--max',os.environ.get('COL_FAULTS','2'),'--jobs','1','--run',cmd,'--out',str(out)]
    print(shlex.join(args),flush=True)
    result=subprocess.run(args)
    if result.returncode not in (0,1):sys.exit(result.returncode)
    with out.open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
        assert rows and all(r['file']==name for r in rows)
        total.extend(rows)
if not sys.argv[1:]:
    # Keep the exact sampled faults, including any surviving changes.
    with Path('oracle/sampled.tsv').open('w') as out:
        writer=csv.DictWriter(out,fieldnames=['file','line','class','was','became','result'],delimiter='\t',lineterminator='\n',extrasaction='ignore')
        writer.writeheader()
        writer.writerows(total)
bad=[r for r in total if r['result']!='refused']
print(len(total),'tried,',len(bad),'unresolved')
sys.exit(bool(bad))
