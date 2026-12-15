"""Stage independent faulty call graphs beside one unmodified suite.

Every edit must be unique inside a function. Clone that function and
every transitive caller, redirecting only the calls among those clones.
Each cloned test observes a single edit. A public check per fault fails
when no comparison detected it. Definitions are emitted in source order.
"""
import re
fn=re.compile(r'(?m)^(?:pub )?fn (\w+)\(.*(?:\n[ \t]+.*)*')
call=re.compile(r'\b(\w+)(?=\()')

def stage(code, tests, edits, offset=0):
    bodies={}
    edges={}
    # Test-only observers can repeat a production expression. They take
    # part in reachability but cannot be the target of a source edit.
    production={m[1] for m in fn.finditer(code)}
    text=code+'\n'+tests
    for m in fn.finditer(text):
        name,body=m[1],m[0]
        assert name not in bodies,name
        bodies[name]=body
        edges[name]=set(call.findall(body))- {name}
    observed=set(re.findall(r'(?m)^pub fn (test_g3_\w+)\(',tests))
    assert observed and observed.issubset(bodies.keys())
    result=[]
    rows=[]
    for i,(old,new) in enumerate(edits, offset):
        assert old!=new and code.count(old)==1,(old,code.count(old))
        targets=[n for n,b in bodies.items() if n in production and old in b]
        assert len(targets)==1,(old,targets)
        target=targets[0]
        hit={target}
        while True:
            prev=len(hit)
            hit.update(n for n in bodies if edges[n].intersection(hit))
            if len(hit)==prev: break
        cases=sorted(observed & hit)
        assert cases,(old,'no callers')
        def name(n):return f'g3_mutant_{i}_'+n
        def redirect(m):return name(m[1]) if m[1] in hit else m[1]
        for n,body in bodies.items():
            if n not in hit: continue
            if n==target: body=body.replace(old,new)
            result.append(call.sub(redirect,body.removeprefix('pub ')))
        check=f'test_g3_refuse_{i}'
        result.append(f'@export_abi\npub fn {check}() -> bool:\n\tfacets fuel\n\tvar refused=false')
        result.extend(f'\tif not {name(n)}(): refused=true' for n in cases)
        result.append('\treturn refused')
        rows.append(dict(check=check,target=target,mutation=[old,new],cases=cases))
    return '\n'.join(result)+'\n',rows

def exercise(run,info,work,laser,code,tests,edits,r):
    import json
    # Keep each translation unit bounded. The original suite still runs
    # in every unit, plus one refusal check per independent fault.
    for start in range(0,len(edits),10):
        batch=edits[start:start+10]
        mutants,rows=stage(code,tests,batch,start)
        path=f'faults_{start}.lsrk'
        (work/path).write_text(code+'\n'+tests+'\n'+mutants)
        print('Checking mutations',start+1,'to',start+len(rows),flush=True)
        report=json.loads(run(laser,'test',path,'--json'))
        assert report['ok'] and report['arms']==r['arms'] and report['failed']==0,report
        assert report['passed']==r['passed']+len(batch),report
        info['commands'][-1].update(mutations=rows,passed=report['passed'],arms=report['arms'])
