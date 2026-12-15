"""Run real source substitutions. A compiler failure is never a kill.
Select the transitive callees of tests involving a changed function.
This keeps unrelated subsystems out of the expensive sanitizer builds.
"""
import re, subprocess
from concurrent.futures import ThreadPoolExecutor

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
    def attempt(item):
        index,line=item
        case=s/("mutation-%d" % index)
        case.mkdir(exist_ok=True)
        name,old,new=line.split('\t')
        # A vendor update can introduce the same text in an unrelated
        # declaration. Require a unique target and edit only its body.
        target=name.partition(' @')[2]
        matches=[k for k,v in declarations_by_name.items() if old in v and (not target or k==target)]
        assert len(matches)==1, (name,matches)
        changed=matches[0]
        assert changed.startswith(('gt_', 'GT_')) and declarations_by_name[changed].count(old)==1, name
        needed=set().union(*(p for p in paths if changed in p))
        assert changed in needed, name
        body=''.join(v.replace(old,new,1) if k==changed else v
                     for k,v in declarations_by_name.items() if k in needed)
        (case/'fault.lsrk').write_text(body)
        p=subprocess.run([laser,'test','fault.lsrk'],cwd=case,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        if p.returncode and 'FAIL' in p.stdout and 'test_' in p.stdout:
            print('refused',name,flush=True)
            return name
        else:
            print('not confirmed',name,p.stdout[-600:],flush=True)
    with ThreadPoolExecutor(max_workers=2) as pool:
        killed=list(pool.map(attempt,enumerate(rows)))
    assert all(killed) and len(killed)==len(rows)
    return killed
