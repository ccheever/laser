"""Find the fixed predicates reaching the mutated file, including helper calls."""
from pathlib import Path
import re

def functions(text):
    return {re.search(r'fn (\w+)\(',f)[1]:f.rstrip() for f in
            re.split(r'(?m)(?=^(?:pub )?fn \w+\()',text) if re.match(r'(?:pub )?fn ',f)}

def select(source,tests,name):
    all_tests=functions(tests)
    targets=set(functions(Path(name+'.lsrk').read_text()))
    bodies={**functions(source),**all_tests}
    calls={n:set(re.findall(r'\b(\w+)\(',f))-{n} for n,f in bodies.items()}
    while True:
        more={n for n,deps in calls.items() if deps & targets}-targets
        if not more:break
        targets.update(more)
    keep={n for n in all_tests if n.startswith('test_web_') and n in targets}
    if not keep:raise ValueError('No fixed predicate reaches '+name)
    while True:
        helpers=set().union(*(calls[n] for n in keep)) & set(all_tests)-keep
        if not helpers:break
        keep.update(helpers)
    return '\n'.join(f for n,f in all_tests.items() if n in keep)
