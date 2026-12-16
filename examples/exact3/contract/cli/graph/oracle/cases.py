"""Run a separate instrumented copy to observe generated test inputs."""
import json
from pathlib import Path
import re
from group_runner import run, work, rust, target, evidence, oracle

tree = work/'tree'
fixtures = target.parent/'graph-fixtures'
fixtures.mkdir(exist_ok=True)
env = dict(CARGO_TARGET_DIR=str(tree/'target'), TMPDIR=str(fixtures))
stock = oracle.parents[1]/'oracle/adapter/integrate.py'


def cases():
    tests = rust/'contract/cli/tests/it'
    return {module+'::'+name for module in ['dataset','locals']
            for name in re.findall(r'#\[test\]\s*fn (\w+)\(', (tests/(module+'.rs')).read_text())}


def harvest_cases():
    output = work/'capture.jsonl'
    output.write_text('')
    tests = tree/'contract/cli/tests'
    harness = tests/'graph_capture.rs'
    src = ['#[path = "support/core_runner.rs"] pub(crate) mod exact_runner;',
           (oracle/'capture.rs').read_text()]
    for module in ['dataset','locals']:
        code = (tests/'it'/(module+'.rs')).read_text()
        code = code.replace('contract::compile(', 'crate::capture_compile(')
        code = code.replace('        Self(path)', '''        crate::capture_app(&path);
        Self(path)''')
        src.append('mod '+module+' {\n'+code+'\n}')
    harness.write_text('\n'.join(src))
    try:
        run(2,'capture',['cargo','test','--offline','--locked','-p','contract',
                         '--test','graph_capture','--','--test-threads=1'],
            cwd=tree, GRAPH_CAPTURE=str(output), **env)
    finally:
        harness.unlink()
    rows = sorted(output.read_text().splitlines())
    assert {json.loads(r)[0] for r in rows} == cases()
    evidence['rungs']['2'][-1].update(cases=len(cases()), inputs=len(rows))
    return '\n'.join(rows)+'\n'
