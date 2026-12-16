"""After a green selected run, remove both audited cases from the witnesses.

Use the real unchanged adapter binary. The synthetic result only covers
the harness logic. It is never a substitute for a run on the other host.
"""
import os, re, json, shutil, tempfile
from pathlib import Path
os.environ.setdefault('RUST_TREE',os.environ.get('EXACT3_BASE',''))
import suite

src=suite.base
with tempfile.TemporaryDirectory() as d:
    suite.base=Path(d)
    gate_names=set(suite.gates)
    cases={}
    for kind in ('stock','capture','adapter'):
        original=(src/(kind+'.log')).read_text()
        results=dict(re.findall(r'^test (\S+) \.\.\. (ok|FAILED)',original,re.M))
        assert set(results.values())=={'ok'} and gate_names<=results.keys()
        for k in gate_names: results[k]='FAILED'
        cases[kind]=results
    failed=suite.compare_results(cases['stock'],cases['capture'],cases['adapter'])
    for f in ('owners','adapter.log'):
        shutil.copyfile(src/f,suite.base/f)
    trace=(src/'trace').read_text().splitlines(True)
    (suite.base/'trace').write_text(''.join(v for v in trace if v.split()[0] not in gate_names))
    truncated={k:v for k,v in suite.records().items() if k not in gate_names}
    evidence=dict(simulated_gate_failures=failed, captures=suite.compare_vectors(truncated,failed,False),
                  bypass=suite.bypass(cases['stock']))
    print(json.dumps(evidence,indent=2))
    assert all(v not in gate_names for v in evidence['bypass']['bypasses'].values())
    (src/'simulated.json').write_text(json.dumps(evidence,indent=2)+'\n')
