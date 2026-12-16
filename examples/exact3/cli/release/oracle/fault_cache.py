"""Reuse only a sweep on the same compiler, joined implementation and test inputs."""
import hashlib
import importlib
import json
from pathlib import Path


def check(run, body, groups):
    oracle = Path('release/oracle')
    inputs = sorted(p for p in run.work.glob('*.lsrk') if p.stem not in ('manual','replay'))
    inputs += sorted(Path('release/vendor').rglob('*.lsrk'))
    inputs += [Path('oracle/run.py'), Path('fix/oracle/batch.py'), Path('oracle/replay.py'),
               Path(__file__)]
    digest = hashlib.sha256(run.report['compiler'].encode() + body.encode())
    for path in inputs:
        digest.update(path.name.encode() + b'\0' + path.read_bytes())
    labels = []
    for name, tests in groups.items():
        module = importlib.import_module('faults_' + name)
        key = digest.copy()
        key.update(Path(module.__file__).read_bytes())
        key.update(tests.encode())
        cache = oracle / ('refused_' + name + '.json')
        result = json.loads(cache.read_text()) if cache.exists() else {}
        if result.get('sha256') != key.hexdigest():
            start = len(run.report['commands'])
            faults = module.mutations(run, body, tests)
            result = dict(sha256=key.hexdigest(), refused=faults,
                          commands=run.report['commands'][start:])
            cache.write_text(json.dumps(result, indent=2) + '\n')
        else:
            print(name, 'cached refusals', len(result['refused']), flush=True)
        labels.extend(result['refused'])
        run.report.setdefault('sweeps', {})[name] = result
    return labels
