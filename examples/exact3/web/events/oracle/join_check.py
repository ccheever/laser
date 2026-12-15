"""Exercise the lead assembler without changing other groups' source or evidence."""
import csv,json,os,sys,subprocess,tempfile
from pathlib import Path

out=Path('join.json').resolve()
os.chdir('..')
sys.path.insert(0,'oracle')
from join import assemble

with open('GROUPS.tsv') as f:
    groups=[r['group'] for r in csv.DictReader(f,delimiter='\t') if Path(r['group']).is_dir()]
report={}
for name,subset in [('events',['events']),('lead',['embed','sanitize','facts','events']),
                    ('all',groups),('without_events',[g for g in groups if g!='events'])]:
    entry=report[name]=dict(groups=subset)
    with tempfile.TemporaryDirectory() as tmp:
        try:
            src=assemble(subset,Path(tmp),entry)
        except ValueError as e:
            entry['error']=str(e)
            print(name,e)
            continue
        for target in ('native64','wasm32'):
            result=json.loads(subprocess.check_output([os.environ['LASER'],'verify',src,'--lean','--target='+target,'--json']))
            assert result['ok'] and result['lean_certify_ok']
            n=result['lean_approved_sites']
            entry[target]=dict(approved=n,residual=result['lean_total_sites']-n)
            print(name,target,entry[target],flush=True)
out.write_text(json.dumps(report,indent=2)+'\n')
if any('error' in item for item in report.values()):sys.exit(1)
