"""Run real source substitutions. A compiler failure is never a kill.
Select the transitive callees of tests involving a changed function.
This keeps unrelated subsystems out of the expensive sanitizer builds.
"""
import re, subprocess

def declarations(source):
    pattern = r'(?m)^(?:@export_abi\n)?(?:pub )?(?:fn|const|record) (\w+)'
    matches = list(re.finditer(pattern, source))
    assert matches
    decls = {m[1]:source[m.start():matches[i+1].start() if i+1<len(matches) else None]
             for i,m in enumerate(matches)}
    assert len(decls)==len(matches)
    return decls

def mutate(src, tests, laser, s, rows):
    declarations_by_name=declarations(src+'\n'+tests)
    names=set(declarations_by_name)
    graph={k:set(re.findall(r'\b\w+\b',v)) & names for k,v in declarations_by_name.items()}
    def closure(k):
        found=set()
        todo=[k]
        while todo:
            name=todo.pop()
            if name in found: continue
            found.add(name)
            todo.extend(graph[name]-found)
        return found
    paths=[closure(k) for k in names if k.startswith('test_')]
    killed=[]
    for line in rows:
        name,old,new=line.split('\t')
        changed=next(k for k,v in declarations_by_name.items() if old in v)
        needed=set().union(*(p for p in paths if changed in p))
        assert changed in needed, name
        body=''.join(v for k,v in declarations_by_name.items() if k in needed)
        (s/'fault.lsrk').write_text(body.replace(old,new,1))
        p=subprocess.run([laser,'test','fault.lsrk'],cwd=s,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        if p.returncode and 'FAIL' in p.stdout and 'test_' in p.stdout:
            print('refused',name,flush=True)
            killed.append(name)
        else:
            print('not confirmed',name,p.stdout[-600:],flush=True)
    assert len(killed)==len(rows)
    return killed
