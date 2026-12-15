import csv,os,shlex,subprocess
from pathlib import Path
from join import sources

def audit(root,work,results,clean,names=None):
    for module in names or sources:
        dest=work/(module+'.tsv')
        dest.unlink(missing_ok=True)
        command='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 oracle/mutant.py'
        args=['kmutate',module+'.lsrk','--root','.','--run',command,'--jobs','2','--out',str(dest)]
        print('mutating',module,flush=True)
        p=subprocess.run(args,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,cwd=root)
        (work/(module+'.audit.log')).write_text(p.stdout)
        record=dict(name='audit_'+module,command=clean(shlex.join(args)),exit=p.returncode,cwd='$GROUP')
        results['rungs']['2'].append(record)
        rows=list(csv.DictReader(dest.open(),delimiter='\t')) if dest.exists() else []
        record.update(seeded=len(rows),refused=sum(r['result']=='refused' for r in rows))
        record['survivors']=[{k:r[k] for k in ('line','was','became','result','source')} for r in rows if r['result']!='refused']
        if not rows or p.returncode or record['survivors']:
            record['output']=clean(p.stdout[-2800:])
            results['failed_steps'].append(record['name'])
        print(p.stdout[:850])
