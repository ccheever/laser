"""Pin sampled replay results to the tested compiler, providers and corpus."""
from collections import Counter
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
import sys
import run


def digest(data):
    return hashlib.sha256(data).hexdigest()


def read(path):
    with path.open() as stream:
        return list(csv.DictReader(stream, delimiter='\t'))


def inputs():
    root, here = run.root, run.here
    group = here.parent
    files = [group/'SOURCES.txt', root/'oracle/focus.py', root/'oracle/schema.py',
             root/'oracle/wasm.mjs', here/'run.py', here/'fast.py', here/'replay.lsrk',
             here/'vectors.txt', root/'svg/SOURCES.txt', root/'calc/SOURCES.txt']
    files += [root/name/'oracle/provider.py' for name in
              ('roles', 'effects', 'properties_text', 'shapes', 'lengths')]
    files += [p for p in (root/'vendor').rglob('*') if p.is_file()]
    files += [group/name for name in (group/'SOURCES.txt').read_text().splitlines()]
    # The focused replay includes the actual K declarations from all
    # providers, excluding unrelated declarations in the same modules.
    return dict(compiler_pin=os.environ['K_PIN'],
                compiler_sha256=digest(Path(shutil.which(os.environ['LASER'])).read_bytes()),
                replay=digest((run.code()+'\n'+run.tests()).encode()),
                inputs={str(p.relative_to(root)):digest(p.read_bytes()) for p in sorted(files)})


def manifest():
    here = run.here
    names = (here.parent/'SOURCES.txt').read_text().splitlines()
    rows = read(here/'sweep-results.tsv')
    totals = read(here/'sweeps.tsv')
    assert set(names) == {r['file'] for r in totals} == {Path(r['file']).name for r in rows}
    for r in totals:
        subset = [v for v in rows if Path(v['file']).name == r['file']]
        counts = Counter(v['result'] for v in subset)
        assert len(subset) == int(r['seeded']) > 0 and int(r['timeout']) == 0
        assert counts == Counter(refused=int(r['refused']), SURVIVED=int(r['equivalent']))
    accepted = Counter((Path(r['file']).name, r['line']) for r in rows if r['result']=='SURVIVED')
    reasons = read(here.parent/'mutation-survivors.tsv')
    assert all(r['reason'].strip() for r in reasons)
    assert not (accepted - Counter((r['file'],r['line']) for r in reasons))
    state = inputs()
    for path in [here/'sweep-results.tsv', here/'sweeps.tsv', here.parent/'mutation-survivors.tsv']:
        state['inputs'][str(path.relative_to(run.root))] = digest(path.read_bytes())
    return dict(state, cases=len(rows), equivalent=sum(accepted.values()),
                command="kmutate lengths/FILE.lsrk --root . --max 12 --jobs 2 --timeout 120 --run 'python3 -B lengths/oracle/fast.py'")


def verify():
    expected = json.loads((run.here/'sweep-state.json').read_text())
    actual = manifest()
    if actual != expected:
        a,b = actual['inputs'],expected['inputs']
        paths = sorted(p for p in a.keys()|b.keys() if a.get(p)!=b.get(p))
        raise AssertionError(('sampled mutation results need refreshing',paths))
    return {k:v for k,v in actual.items() if k != 'inputs'}


if __name__ == '__main__':
    if sys.argv[1:] == ['--record']:
        (run.here/'sweep-state.json').write_text(json.dumps(manifest(),indent=2)+'\n')
    else:
        print(verify())
