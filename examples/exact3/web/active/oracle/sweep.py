"""Sample the same deterministic faults in each group-owned source."""
import csv,json,os,shlex,subprocess
from pathlib import Path

def sweep(D):
    rows=[]
    env=dict(os.environ,WEB_SIBLINGS=str(Path('..').resolve()),CARGO_TARGET_DIR=str(D/'mutation-target'))
    check='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; export CARGO_TARGET_DIR="$ACTIVE_MUTATION_TARGET"; ./check.sh '
    env['ACTIVE_MUTATION_TARGET']=env['CARGO_TARGET_DIR']
    result=[]
    for file in sorted(Path('.').glob('*.lsrk')):
        name=file.stem
        log=D/(name+'.tsv')
        command=['kmutate',str(file),'--root','.','--max','8','--seed','1',
                 '--run',check+('test' if name=='live_reader' else 'mutation'),'--out',str(log)]
        subprocess.run(command,env=env,check=True)
        entries=list(csv.DictReader(log.open(),delimiter='\t'))
        result.append(dict(command=shlex.join(command).replace(str(D),'$TMPDIR'),
                           tried=len(entries),refused=sum(x['result']=='refused' for x in entries)))
        rows.extend(entries)
    save(rows)
    Path('sweep.json').write_text(json.dumps(result,indent=2)+'\n')
    return result

def save(rows):
    files={p.name for p in Path('.').glob('*.lsrk') if p.name!='templates.lsrk'}
    assert {r['file'] for r in rows}==files
    assert all(sum(r['file']==f for r in rows)==8 for f in files)
    with open('sweep.tsv','w') as f:
        w=csv.DictWriter(f,delimiter='\t',fieldnames=rows[0].keys(),lineterminator='\n')
        w.writeheader()
        w.writerows(rows)
    assert all(r['result']=='refused' for r in rows)
