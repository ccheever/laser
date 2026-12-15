import csv
from pathlib import Path
import shutil

def audit(root,work,run,report,modules):
    stage=work/'audit'
    stage.mkdir(exist_ok=True)
    for p in (root/'vendor/base').glob('*.lsrk'):
        shutil.copyfile(p,stage/p.name)
    for name in ['text.lsrk','vectors.tsv','replay.py']:
        shutil.copyfile(work/name,stage/name)
    for name in modules:
        (stage/name).parent.mkdir(exist_ok=True,parents=True)
        shutil.copyfile(root/name,stage/name)
    for name in ['audit_run.py','pages_test.lsrk','values_test.lsrk','scenario_test.lsrk','preview_test.lsrk','why_test.lsrk','messages_test.lsrk','join.py']:
        shutil.copyfile(root/'oracle'/name,stage/name)
    known=set()
    with (root/'mutation-survivors.tsv').open() as f:
        for row in list(csv.reader(f,delimiter='\t'))[1:]:
            if row[4]:
                known.add(tuple(row[:4]))
    seen=set()
    for name in modules:
        if '/' in name or name in report.get('skip',[]): continue
        (stage/'subject').write_text(name)
        cmd=('if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
             +'exec python3 audit_run.py')
        path=work/(name+'.tsv')
        path.unlink(missing_ok=True)
        step='audit_'+name
        run(2,step,['kmutate',name,'--root','.','--max','40','--seed','1',
            '--out',path,'--run',cmd],cwd=stage)
        rows=list(csv.DictReader(path.open(),delimiter='\t'))
        entry=report['rungs']['2'][-1]
        entry['seeded']=len(rows)
        entry['refused_count']=sum(r['result']=='refused' for r in rows)
        survivors=[r for r in rows if r['result']=='SURVIVED']
        seen.update((r['file'],r['line'],r['was'],r['became']) for r in survivors)
        entry['survived']=len(survivors)
        if not rows or len(rows)!=entry['refused_count']+len(survivors):
            report['failed_steps'].append('incomplete '+name)
        if survivors and entry['exit']==1:
            report['failed_steps'].remove(step)
    for item in sorted(known^seen):
        report['failed_steps'].append('unmatched mutation '+str(item))
