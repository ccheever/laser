"""Replay committed tests in each kmutate copy. Keep the copy self-contained."""
from pathlib import Path
import os, re, subprocess
from mutate import declarations

def join(line):
    path,*names=line.split()
    data=Path(path).read_text()
    if not names: return data
    decls=declarations(data)
    return '\n'.join(decls[k] for k in names)

def source():
    return '\n'.join(join(line) for line in Path('modules').read_text().splitlines())

if __name__=='__main__':
    body=source()+'\n'+Path('oracle/replay.lsrk').read_text()+'\n'+Path('oracle/vectors.lsrk').read_text()
    tests=re.findall(r'pub fn (test_\w+)\(',body)
    # In a mutant, run every test whose transitive calls reach the edit.
    # An unchanged copy always runs the entire suite.
    ref=Path(os.environ['GT_REFERENCE'])
    current=declarations(body)
    base=declarations(ref.read_text())
    changed={k for k in base if current.get(k)!=base[k]}
    if changed:
        graph={k:set(re.findall(r'\b\w+\b',v)) & current.keys() for k,v in current.items()}
        def closure(test):
            out=set()
            todo=[test]
            while todo:
                k=todo.pop()
                if k in out: continue
                out.add(k)
                todo.extend(graph[k]-out)
            return out
        tests=[test for test in tests if closure(test)&changed]
        if not tests: raise SystemExit(0)
        needed=set().union(*(closure(test) for test in tests))
        body=''.join(v for k,v in current.items() if k in needed)
    tests.sort(key=lambda t: t!="test_empty_and_flags")
    body+='\n@export_abi\npub fn gt_run() -> u32:\n'
    for i,test in enumerate(tests,1):
        body+=f'\tif not {test}(): return {i}\n'
    Path('seed.lsrk').write_text(body+'\treturn 0\n')
    p=subprocess.run([os.environ['LASER'],'run','seed.lsrk','--entry','gt_run'],text=True,stdout=subprocess.PIPE)
    assert p.returncode==0 and p.stdout.strip()=='0',p.stdout
