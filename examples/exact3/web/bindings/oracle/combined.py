"""Reproduce the shared assembly without updating the lead's outputs."""
import csv,json,os,sys
from pathlib import Path
dest=Path('combined.json').resolve()
os.chdir('..')
sys.path.insert(0,'oracle')
import join
groups=[row['group'] for row in csv.DictReader(open('GROUPS.tsv'),delimiter='\t') if Path(row['group']).is_dir()]
log={'groups':groups,'compiler_pin':os.environ['K_PIN']}
work=Path(os.environ['TMPDIR'])
try:
    join.build(groups,work,log)
except ValueError as error:
    log['failure']=str(error)
    print(error,flush=True)
    if 'conflicting json.lsrk' not in str(error) or 'records/vendor/op' not in str(error): raise
    # Keep the failed full assembly and independently test the remainder.
    subset=[g for g in groups if g!='records']
    trial=log['subset']={'groups':subset}
    try:
        join.build(subset,work,trial)
    except ValueError as error:
        trial['failure']=str(error)
        print(error,flush=True)
        owners=[g for g in groups if g in ('embed','facts','bindings')]
        join.build(owners,work,log.setdefault('lead',{'groups':owners}))
    sys.exit(1)
finally:
    dest.write_text(json.dumps(log,indent=2)+'\n')
