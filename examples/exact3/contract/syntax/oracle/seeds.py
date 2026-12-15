"""Run each seeded change against the complete named test family."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import os
import re
import subprocess

# Keep the intended test family and the transitive closure of its
# declarations. The positive run exercises every test in the full join.
# Mutation still has to fail that exact family on the three-arm runner.
def declarations(code):
    heads=list(re.finditer(r"(?m)^(?:@export_abi\n)?(?:pub )?(?:fn|record|sum|const) (\w+)",code))
    units={}
    for i,head in enumerate(heads):
        assert head[1] not in units
        stop=heads[i+1].start() if i+1<len(heads) else len(code)
        units[head[1]]=code[head.start():stop]
    return units

def select(prefix, units, dependencies):
    todo=[n for n in units if n.startswith(prefix)]
    assert todo,prefix
    keep=set()
    while todo:
        name=todo.pop()
        if name in keep: continue
        keep.add(name)
        todo.extend(dependencies[name]-keep)
    return ''.join(body for name,body in units.items() if name in keep)

# Check every selector before compiling the first mutant. A repeated
# substring in a later production must not cost an entire partial sweep.
def prepare(tests, seeds):
    units=declarations(tests)
    dependencies={}
    for symbol,body in units.items():
        code=re.sub(r'b"(?:[^"\\]|\\.)*"|//[^\n]*','',body)
        dependencies[symbol]=set(re.findall(r'\b\w+\b',code)) & units.keys()

    assert len(set(x[0] for x in seeds))==len(seeds)
    selected={}
    jobs=[]
    for name,old,new,test in seeds:
        prefix='test_cs_cursor_' if test in ['credit','hidden','reserved'] else 'test_cs_cst_' if test=='crossing' else 'test_cs_'
        target=prefix+test
        assert tests.count(old)==1,(name,old)
        if target not in selected:
            selected[target]=select(target,units,dependencies)
        source=selected[target]
        assert source.count(old)==1,(name,old)
        jobs.append((name,old,new,target,source))
    return jobs

def run(tests, seeds):
    workers = int(os.environ.get("CS_MUTATION_JOBS", "1"))
    if workers not in (1, 2, 3):
        raise SystemExit("CS_MUTATION_JOBS must be 1, 2 or 3")

    def trial(job):
        name,old,new,target,source = job
        source=source.replace(old,new)
        path=Path(f"change_{name}.lsrk")
        path.write_text(source)
        outcome=subprocess.run([os.environ['LASER'],'test',str(path)],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        path.with_suffix('.log').write_text(outcome.stdout)
        if outcome.returncode==0 or "FAIL "+target not in outcome.stdout:
            raise SystemExit(f"{name} survived or failed unexpectedly\n{outcome.stdout[-550:]}")
        return name

    # Unique filenames isolate the drivers. Publish in declaration order.
    jobs = prepare(tests, seeds)
    with ThreadPoolExecutor(max_workers=workers) as pool:
        for name in pool.map(trial, jobs):
            print(name,"rejected",flush=True)
