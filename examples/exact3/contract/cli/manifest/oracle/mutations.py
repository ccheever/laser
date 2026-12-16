"""Rejoin the source for every mutation. No generated ABI is an input."""
import csv
import shutil
from group_runner import run,repo,work,evidence,failures

def sweep():
    folder=work/'negative'
    folder.mkdir(exist_ok=True)
    for path in [*work.glob('*.lsrk'),work/'order',work/'frames',work/'native.py',work/'compare.rs']:
        shutil.copyfile(path,folder/path.name)
    cmd='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; exec python3 native.py'
    for name in (folder/'order').read_text().split():
        if name in ("schema_data","messages"): continue  # Constant bytes checked in full against the schema.
        dest=work/(name+'-sample.tsv')
        args=['kmutate',name+'.lsrk','--root','.', '--max','3','--jobs','2',
              '--seed','1','--timeout','180','--out',dest,'--run',cmd]
        run(2,'sample_'+name,args,cwd=folder,exits=(0,1))
        rows=list(csv.DictReader(dest.open(),delimiter='\t'))
        refused=sum(r['result']=='refused' for r in rows)
        survived=[r for r in rows if r['result']=='SURVIVED']
        print(name,len(rows),refused,survived)
        evidence['rungs']['2'][-1].update(seeded=len(rows),refused=refused,survivors=survived)
        if not rows or len(rows)!=refused:
            failures.append('sample_'+name)
