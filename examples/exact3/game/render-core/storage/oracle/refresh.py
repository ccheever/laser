"""Re-run only changed mutation subsets. Each stored hash identifies its compiler."""
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
from sweep import prepare

here=Path(__file__).resolve().parent
original=set("""dirty mirror query directory edits pages runs generations index walk owners sparse routing leases claims rows""".split())

def stage(work,name,dst):
    if Path(name).stem in original:
        with tempfile.TemporaryDirectory(dir=work) as d:
            base=Path(d)
            shutil.copyfile(work/'original-tests.lsrk',base/'tests.lsrk')
            return prepare(base,name,dst)
    digest=prepare(work,name,dst)
    return hashlib.sha256((digest+Path(__file__).read_text()).encode()).hexdigest()

def refresh(work,pin,names):
    os.environ['STORAGE_PIN']=pin
    report=json.loads((here/'sweep.json').read_text())
    table=list(csv.DictReader((here/'sweep.tsv').open(),delimiter='\t'))
    assert report['sha256']==hashlib.sha256((here/'sweep.tsv').read_bytes()).hexdigest()
    prior=report['files']
    out=[]
    for name in names:
        with tempfile.TemporaryDirectory(dir=work) as d:
            dst=Path(d)
            digest=stage(work,name,dst)
            if prior.get(name,{}).get('inputs')==digest and prior[name].get('compiler',pin)==pin:
                prior[name]['compiler']=pin
                out.extend(r for r in table if r['file']==name)
                continue
            print('Sweeping',name,digest,flush=True)
            prefix='. "$LANE_ROOT/lane-env.sh" && ' if os.environ.get('LANE_ROOT') else ''
            fast=prefix+'python3 sweep.py fault '+name
            full=prefix+'{ test -s tests.wasm || python3 sweep.py fault '+name+'; } && "$LASER" test tests.lsrk --json --native-timeout-ms 3600000'
            path=work/(name+'.tsv')
            process=subprocess.run(['kmutate',dst/name,'--root',dst,'--max','40','--jobs','2',
                                    '--fast',fast,'--run',full,'--out',path])
            assert path.exists() and process.returncode in (0,1),process
            rows=list(csv.DictReader(path.open(),delimiter='\t'))
            assert rows and len(rows)<=40
            prior[name]=dict(inputs=digest,tried=len(rows),refused=sum(r['result']=='refused' for r in rows),compiler=pin)
            out.extend(rows)
    with (here/'sweep.tsv').open('w') as f:
        writer=csv.DictWriter(f,fieldnames=list(out[0]),delimiter='\t',lineterminator='\n')
        writer.writeheader()
        writer.writerows(out)
    report['sha256']=hashlib.sha256((here/'sweep.tsv').read_bytes()).hexdigest()
    (here/'sweep.json').write_text(json.dumps(report,indent=2)+'\n')

if __name__=='__main__':
    import sys
    refresh(Path(sys.argv[1]),os.environ['K_PIN'],Path('sources.order').read_text().split())
