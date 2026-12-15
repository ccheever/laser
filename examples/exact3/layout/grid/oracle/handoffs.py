"""Supplement the joined stock tests with native ownership probes."""
import json
import os
import re
from pathlib import Path
from runpy import run_path


def probe(run, work):
    directory = work/'overlay/layout/grid/src/simple_inline'
    adapter = directory/'support.rs'
    original = adapter.read_text()
    support = Path('support/oracle')
    rows = (support/'vectors.tsv').read_text().splitlines()
    data = [r for r in rows if r.startswith(('6\t', '7\t'))]
    files = {
        'gd_loans.tsv': '\n'.join(data)+'\n',
        'gd_holds.rs': (support/'adapter/holds.rs').read_text(),
        'gd_recorder.rs': (support/'guards.rs').read_text().split('fn capture(')[0],
    }
    assert all(not (directory/name).exists() for name in files)
    try:
        for name, body in files.items():
            (directory/name).write_text(body)
        adapter.write_text(original+'\n'+(support/'handoffs.rs').read_text())
        log = run('cargo','test','--offline','--locked','--target-dir', work/'integrated',
                  '-p','exact-layout-grid','--lib','grid_support_handoffs','--',
                  '--nocapture','--test-threads=1',cwd=work/'overlay')
        found = re.findall(r'grid handoffs (\d+) (\d+)', log)
        assert len(found)==1, log[-600:]
        counts = [int(n) for n in found[0]]
        assert min(counts)>0 and counts==[sum(r[0]==i for r in data) for i in '67']
        return dict(pool=counts[0],release=counts[1])
    finally:
        adapter.write_text(original)
        for name in files:
            (directory/name).unlink(missing_ok=True)


def additional_checks(run, rust, work, evidence):
    evidence['support_handoffs'] = probe(run, work)
    # Run each ignored case on the reference and this exact overlay.
    def compare(*args, cwd, env, reject):
        if cwd!=rust:
            env['CARGO_TARGET_DIR']=str(work/'integrated')
        return run(*args,cwd=cwd,env=env,reject=reject)
    saved = Path.cwd()
    try:
        os.chdir('tracks')
        evidence['ignored_block'] = run_path('oracle/extra_checks.py')['mixed'](compare,rust,work)
    finally:
        os.chdir(saved)
    print(evidence['support_handoffs'], evidence['ignored_block'],flush=True)
    Path('oracle/handoffs.json').write_text(json.dumps(evidence,indent=2)+'\n')
