from integration import *
from collections import Counter
from adapter.install import install
import csv
def run_cases(label):
    cmd=['cargo','test','--locked','--offline','-p','contract','--test','it','--no-run','--message-format=json']
    p=subprocess.run(cmd,cwd=tree,env=environment(),stdout=subprocess.PIPE,text=True)
    records=[json.loads(x) for x in p.stdout.splitlines()]
    if p.returncode:
        for obj in records:
            if obj['reason']=='compiler-message':print(obj['message']['rendered'])
        p.check_returncode()
    exe,=[r['executable'] for r in records if r['reason']=='compiler-artifact' and r['target']['name']=='it' and r['executable']]
    modules=[P(r['rust_path']).stem+'::' for r in csv.DictReader(open('coverage.csv')) if r['kind']=='test']
    cases={}
    for module in modules:
        names=subprocess.check_output([exe,'--list',module],text=True,cwd=src.parent,env=environment())
        names=re.findall(r'^(\w+::\w+): test$',names,re.M)
        assert names
        for name in names:
            trace=work/'calls'
            trace.unlink(missing_ok=True)
            r=subprocess.run([exe,'--exact',name,'--test-threads=1'],cwd=src.parent,env=dict(environment(),FV_TRACE=str(trace)),stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            counts=Counter(trace.read_text().splitlines() if trace.exists() else [])
            cases[name]=dict(exit=r.returncode,calls=dict(counts))
            if r.returncode or '1 passed' not in r.stdout:
                cases[name]['output']=r.stdout.replace(str(tree),'$TREE').replace(str(work.parent.parent),'$SCRATCH')[-2200:]
                print('FAIL',name)
        print(module,len(names),sum(bool(cases[k]['calls']) for k in names),flush=True)
    (work/(label+'-cases.json')).write_text(json.dumps(cases,indent=2))
    return cases
if __name__=='__main__':
    if 'stock' in sys.argv: run_cases('stock')
    else:
        stage()
        install(src,work)
        run_cases('adapter')
