"""Run focused mutation checks against the committed Rust vectors."""
import csv,json,os,shlex,subprocess,sys
from pathlib import Path
from focus import fingerprints
dest=Path(os.environ['S'])/'audit'
dest.mkdir(exist_ok=True)
files=sys.argv[1:] or sorted(str(p) for p in Path('.').glob('*.lsrk') if p.name!='types.lsrk')
total=[]
for name in files:
    out=dest/(name+'.tsv')
    out.unlink(missing_ok=True)
    cmd='python3 oracle/faults.py '+shlex.quote(name)
    args=['kmutate',name,'--root','.','--max',os.environ.get('COL_FAULTS','40'),'--seed',os.environ.get('COL_SEED','1'),'--jobs','1','--run',cmd,'--out',str(out)]
    print(shlex.join(args),flush=True)
    result=subprocess.run(args,env=dict(os.environ,COL_FINGERPRINTS=json.dumps(fingerprints(name))))
    if result.returncode not in (0,1) or not out.is_file():sys.exit(result.returncode or 1)
    with out.open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
        assert rows and all(r['file']==name for r in rows)
        total.extend(rows)
if not sys.argv[1:]:
    # Keep the exact sampled faults, including any surviving changes.
    with (dest/'sampled.tsv').open('w') as out:
        writer=csv.DictWriter(out,fieldnames=['file','line','class','was','became','result'],delimiter='\t',lineterminator='\n',extrasaction='ignore')
        writer.writeheader()
        writer.writerows(total)
def identity(row):
    return tuple(row[k] for k in ('file','line','class','was','became'))
with Path('mutation-survivors.tsv').open() as f:
    equivalent={identity(r) for r in csv.DictReader(f,delimiter='\t') if r['reason'].strip()}
bad=[r for r in total if r['result']!='refused']
unknown=[r for r in bad if r['result']!='SURVIVED' or identity(r) not in equivalent]
print(len(total),'tried,',len(total)-len(bad),'refused,',len(bad)-len(unknown),'documented,',len(unknown),'unresolved')
sys.exit(bool(unknown))
