import csv,os,subprocess,sys
from collections import Counter
from pathlib import Path

work=Path(os.environ['TMPDIR'])/'audit'
work.mkdir(exist_ok=True)
os.environ['TMPDIR']=str(work)
os.environ['WEB_ROUTING_HOME']=str(Path.cwd())
script='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B "$WEB_ROUTING_HOME/oracle/mutate.py"'
outcomes=[]
for f in sorted(map(Path,sys.argv[1:]) if sys.argv[1:] else Path('.').glob('*.lsrk')):
    dest=work/(f.stem+'.tsv')
    # Retain both original edits and add two more for the route owner.
    limit=4 if f.name=='route_view.lsrk' else 2
    cmd=['kmutate',str(f),'--root','.','--jobs','1','--max',str(limit),'--seed','1212','--out',str(dest),'--run',script]
    p=subprocess.run(cmd,capture_output=True,text=True)
    print(f,(p.stdout+p.stderr)[-900:],flush=True)
    if p.returncode not in (0,1) or 'unchanged copy passed' not in p.stdout+p.stderr:raise RuntimeError(p.stdout+p.stderr)
    with dest.open() as stream:
        rows=list(csv.DictReader(stream,delimiter='\t'))
        assert len(rows)==limit
        outcomes.extend(rows)
    with open(work/'subset.tsv' if sys.argv[1:] else 'mutation-sample.tsv','w') as stream:
        writer=csv.DictWriter(stream,fieldnames=list(rows[0]),delimiter='\t',lineterminator='\n')
        writer.writeheader()
        writer.writerows(outcomes)
print(Counter(r['result'] for r in outcomes))
from smoke import check
print(check(outcomes))
