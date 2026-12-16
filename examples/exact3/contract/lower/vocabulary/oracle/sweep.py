"""Sample only named files. Leave unchanged samples at their original pin."""
import json
import os
from pathlib import Path
import subprocess
import sys

group=Path.cwd()
os.environ['VOCAB_ORIGINAL']=str(group)
work=Path(os.environ['CARGO_TARGET_DIR'])/'vocabulary/mutations'
os.environ['VOCAB_MUTATIONS']=str(work)
work.mkdir(parents=True,exist_ok=True)
os.environ['TMPDIR']=str(work)
prefix='. "$LANE_ROOT/lane-env.sh" && ' if os.environ.get('LANE_ROOT') else ''
files=Path('sources.txt').read_text().splitlines()+['motion.lsrk']
if not sys.argv[1:]:
    raise SystemExit('name the changed files, e.g. ./check.sh sweep dataset_job.lsrk')
for name in sys.argv[1:]:
    assert name in files and not name.startswith('vendor/')
    results=work/(name+'.tsv')
    results.unlink(missing_ok=True)
    if name=='seams.lsrk':
        import join_group
        from seam_mutant import focus,evidence
        template,names=focus()
        (work/'seams-input.json').write_text(json.dumps([template,names]))
        fast='python3 -B oracle/seam_mutant.py fast'
        native='python3 -B oracle/seam_mutant.py native'
    elif name=='dataset_job.lsrk':
        fast='python3 -B oracle/job_mutant.py fast'
        native='python3 -B oracle/job_mutant.py native'
    else:
        fast='python3 -B oracle/mutant.py'
        native=fast+' native'
    result=subprocess.run(['kmutate',name,'--root','.','--max','40','--jobs','2',
                           '--timeout','1500','--seed','1','--out',results,
                           '--fast',prefix+fast,'--run',prefix+native])
    if not results.exists(): raise SystemExit(result.returncode or 1)
    if name=='seams.lsrk':
        receipt=evidence(results,template,names)
        results.with_suffix('.json').write_text(json.dumps(receipt,indent=2)+'\n')
    elif name=='dataset_job.lsrk':
        from job_evidence import job_evidence
        evidence=job_evidence(results,group)
        results.with_suffix('.json').write_text(json.dumps(evidence,indent=2)+'\n')
    else:
        rows=results.read_text().splitlines()[1:]
        if not rows and name!='tables.lsrk': raise SystemExit(f'{name} had no faults')
        for row in rows:
            file,line,_,old,new,status,*_=row.split('\t')
            if status=='refused': continue
            explanation=f'{file}\t{line}\t{old} to {new}\t'
            assert status=='SURVIVED' and explanation in Path('mutation-survivors.tsv').read_text(),row
