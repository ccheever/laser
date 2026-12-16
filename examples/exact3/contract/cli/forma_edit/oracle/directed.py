"""Reuse only an identical pair of baseline and seeded Wasm replays."""
from stage import here,work
import audit,verify,json,os

def check(source,tests,run):
    path=here/'directed.json'
    common=dict(pin=os.environ['K_PIN'],dependencies=audit.sha(json.dumps(audit.common(),sort_keys=True).encode()),
                checks=audit.digests([p.relative_to(here.parent) for p in (here/'check.py',here/'directed.py')]))
    prior=json.loads(path.read_text()) if path.exists() else {}
    cached=prior.get('pairs',{}) if prior.get('common')==common else {}
    results={}
    pending=[]
    executed=[]
    def replay(rung,args,expect=False):
        # verify.mutations emits a build and execution on the original
        # followed by the same two commands on the fault. Collect both
        # input hashes before accepting or replacing a cached result.
        if rung==1:
            assert args[1]=='build'
            pending.append(((work/args[2]).read_bytes(),args))
            return
        assert args==['node','wasm.js'] and len(pending)==1+int(expect)
        if not expect:return
        (base,cmd),(mutant,other)=pending
        pending.clear()
        name=cmd[2]
        assert cmd==other and base!=mutant and name not in results
        hashes=dict(original=audit.sha(base),mutated=audit.sha(mutant))
        if cached.get(name)!=hashes:
            for data,fail in [(base,False),(mutant,True)]:
                (work/name).write_bytes(data)
                run(1,cmd)
                run(2,args,fail)
            executed.append(name)
        results[name]=hashes
    os.environ.pop('FE_MUTATION_FILES',None)
    count=verify.mutations(source,tests,replay)
    assert not pending and len(results)==count
    path.write_text(json.dumps(dict(common=common,pairs=results),indent=2)+'\n')
    return dict(total=count,run=executed,cached=count-len(executed))
