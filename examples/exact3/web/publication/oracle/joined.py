"""Run the lead's assembler on the publication dependency closure."""
import csv,json,os,subprocess,sys,tempfile
from pathlib import Path

root=Path(__file__).resolve().parents[1]
web=root.parent
os.chdir(web)
sys.path.insert(0,str(web/'oracle'))
import join

# History already carries the required routing exports in routing_bytes.
needed={'embed','sanitize','history','pages','output','publication'}
with open('GROUPS.tsv') as f:
    groups=[r['group'] for r in csv.DictReader(f,delimiter='\t') if r['group'] in needed]
assert set(groups)==needed
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as temp:
    log={}
    path=join.assemble(groups,Path(temp),log)
    check=subprocess.run([os.environ['LASER'],'check',path,'--json'],text=True,stdout=subprocess.PIPE)
    info=json.loads(check.stdout)
    assert check.returncode==0 and info['ok'],info
    result=dict(compiler_pin=os.environ['K_PIN'],groups=groups,sources=len(log['sources']),
                modules=info['modules'],joined_sha256=log['sha256'][path.name],ok=True)
    (Path(os.environ['TMPDIR'])/'joined.json').write_text(json.dumps(result,indent=2)+'\n')
    print(result)
