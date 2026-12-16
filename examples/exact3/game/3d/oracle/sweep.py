"""Cache only complete, successful directed fault batches in lane scratch."""
import hashlib
import json
import os
from pathlib import Path
import tempfile

from test_result import require_complete


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def inputs(info, work):
    # The joined suite contains every selected K body, vector and test.
    # Include even unused vendor files and the scripts that build the suite.
    scripts = sorted([*Path('oracle').glob('*.py'), *Path('.').glob('*/oracle/*.py'),
                      *Path('.').glob('*/check.sh'), Path('check.sh')])
    vendor = sorted(Path('vendor').rglob('*.lsrk'))
    assert scripts and vendor
    def fingerprint(paths):
        return digest(b''.join(str(p).encode() + b'\0' + hashlib.sha256(p.read_bytes()).digest()
                               for p in paths))
    return dict(compiler=info['compiler'], exact3=info['exact3'], host=info['host'],
                scripts=fingerprint(scripts), vendor=fingerprint(vendor),
                suite=digest((work/'suite.lsrk').read_bytes()))


def check(run, info, work, laser, path, keys, original, rows):
    args = ['test', path, '--json']
    keys = dict(keys, batch=digest((work/path).read_bytes()), args=args)
    key = digest(json.dumps(keys, sort_keys=True).encode())
    cache = Path(os.environ['LASER_CACHE_DIR'])/'game-3d-faults'
    record = cache/(key + '.json')
    reuse = record.is_file() and os.environ.get('G3_FRESH_FAULTS') != '1'
    if reuse:
        data = json.loads(record.read_bytes())
        assert data['inputs'] == keys
        raw = data['report'].encode()
        assert data['sha256'] == digest(raw)
    else:
        raw = run(laser, *args, binary=True)
    report = require_complete(raw, [path])
    assert report['arms'] == original['arms'] and report['fuel_exhausted'] == 0
    assert report['passed'] == original['passed'] + len(rows)
    names = [t['name'] for t in report['entries'][0]['tests']]
    expected = [t['name'] for t in original['entries'][0]['tests']] + [r['check'] for r in rows]
    assert sorted(names) == sorted(expected), path
    if reuse:
        # Keep command indexes aligned with the raw logs. No compiler call
        # is attributed to the current run for a replayed report.
        (work/f"run{len(info['commands'])}.log").write_bytes(raw)
        info['commands'].append(dict(command='verify cached fault report ' + path, exit=0))
    else:
        cache.mkdir(parents=True, exist_ok=True)
        with tempfile.NamedTemporaryFile('w', dir=cache, delete=False) as f:
            json.dump(dict(inputs=keys, report=raw.decode(), sha256=digest(raw)), f)
        os.replace(f.name, record)
    info['commands'][-1].update(mutations=rows, passed=report['passed'], arms=report['arms'],
                                cached=reuse, inputs=keys, report_sha256=digest(raw))
