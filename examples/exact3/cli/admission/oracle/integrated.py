"""Exercise all CLI test inputs with the lead's joint adapter and verifier."""
import json
import os
import re
import sys
from pathlib import Path

def suites(run, join, oracle):
    from integration import integration
    w = run.work / 'combined'
    w.mkdir()
    paths, pending = join.stitch(w, join.groups())
    build = json.loads(run.run(run.laser, 'build', 'joined.lsrk', '--release',
                               '--lean', '--emit-abi', 'abi', '--static-lib',
                               'libmanual.a', '--json', cwd=w))
    assert build['ok'] and build['verification_mode'] == 'lean4'
    record = dict(host=run.report['host'], compiler=run.report['compiler'],
                  exact3=run.report['exact3'], rustc=run.run('rustc', '--version').strip(),
                  approved=build['lean_approved'],
                  residual=build['lean_total']-build['lean_approved'],
                  sources=paths, pending=pending, build=run.report['commands'][-2])
    results = integration(run.oracle, w, run.tree)
    record['suites'] = results
    target = Path(os.environ['CARGO_TARGET_DIR'])/'xcli'
    text = (target/'adapter-exact-cli.log').read_text()
    cases = {}
    for file in ['module.rs', 'table/authored.rs']:
        src = (run.tree/'cli/tests'/file).read_text()
        names = re.findall(r'#\[test\]\s+fn (\w+)\(', src)
        assert names
        for name in names:
            found = re.findall(r'^test (?:\w+::)*'+name+r' \.\.\. (ok|FAILED|ignored)$', text, re.M)
            cases[name] = found
    record['assigned'] = cases
    (oracle.parent/'integrated.json').write_text(json.dumps(record, indent=2)+'\n')
    for row in results['adapter'].values():
        assert row['passed'] and row['same_test_outcomes'], row
    assert all(v == ['ok'] for v in cases.values()), cases
    return record
