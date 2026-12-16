from integration import *
from collections import Counter
from adapter.install import install
import csv
def run_cases(label,only=None):
    cmd=['cargo','test','--locked','--offline','-p','contract','--test','it','--no-run','--message-format=json']
    p=subprocess.run(cmd,cwd=tree,env=environment(),stdout=subprocess.PIPE,text=True)
    records=[json.loads(x) for x in p.stdout.splitlines()]
    if p.returncode:
        for obj in records:
            if obj['reason']=='compiler-message':print(obj['message']['rendered'])
        p.check_returncode()
    exe,=[r['executable'] for r in records if r['reason']=='compiler-artifact' and r['target']['name']=='it' and r['executable']]
    modules=[P(r['rust_path']).stem+'::' for r in csv.DictReader(open('coverage.csv')) if r['kind']=='test']
    if only:modules=[m for m in modules if m[:-2] in only]
    assert modules
    cases={}
    for module in modules:
        names=subprocess.check_output([exe,'--list',module],text=True,cwd=src.parent,env=environment())
        names=re.findall(r'^(\w+::\w+): test$',names,re.M)
        assert names
        for name in names:
            scales=work/'scale.calls'
            scales.unlink(missing_ok=True)
            design=work/'design.calls'
            design.unlink(missing_ok=True)
            trace=work/'calls'
            trace.unlink(missing_ok=True)
            r=subprocess.run([exe,'--exact',name,'--test-threads=1'],cwd=src.parent,env=dict(environment(),FV_TRACE=str(trace),FV_SCALE_TRACE=str(scales),FV_DESIGN_TRACE=str(design)),stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            counts=Counter(trace.read_text().splitlines() if trace.exists() else [])
            parsed=0
            if design.exists():
                assert label=='adapter'
                parsed=int(subprocess.check_output([work/'oracle','replay'],input=design.read_bytes(),cwd=work))
                assert parsed>0
            indices=0
            if scales.exists():
                assert label=='adapter'
                indices=int(subprocess.check_output([work/'oracle','replay-scale'],input=scales.read_bytes(),cwd=work))
                assert indices>0
            cases[name]=dict(exit=r.returncode,calls=dict(counts),designs=parsed,scales=indices)
            if r.returncode or '1 passed' not in r.stdout:
                cases[name]['output']=r.stdout.replace(str(tree),'$TREE').replace(str(work.parent.parent),'$SCRATCH')[-2200:]
                print('FAIL',name)
        print(module,len(names),sum(bool(cases[k]['calls']) for k in names),sum(bool(cases[k]['designs']) for k in names),sum(bool(cases[k]['scales']) for k in names),flush=True)
    (work/(label+'-cases.json')).write_text(json.dumps(cases,indent=2))
    return cases
if __name__=='__main__':
    if 'stock' in sys.argv: run_cases('stock')
    else:
        stage()
        install(src,work)
        run_cases('adapter',sys.argv[1:])
