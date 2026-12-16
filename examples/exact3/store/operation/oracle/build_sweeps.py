"""Verify the changed generator modules against their recorded samples."""
import csv
import hashlib
import json
import os
from pathlib import Path

s = Path(os.environ['S'])


def sample(name):
    inputs = [Path(f) for f in ('sha256.lsrk', 'schema.lsrk', 'emit.lsrk',
                                'oracle/seed-codegen.py', 'oracle/codegen-vectors.lsrk')]
    if name == 'schema':
        inputs += [Path('oracle/schema-vectors.lsrk'), Path('oracle/schema-guards.lsrk')]
    inputs += sorted(Path('vendor/base').glob('*.lsrk'))
    results = Path(f'oracle/{name}-sweep.tsv')
    inputs.append(results)
    with results.open() as file:
        rows = list(csv.DictReader(file, delimiter='\t'))
    assert 0 < len(rows) <= 40
    assert all(row['file'] == name+'.lsrk' for row in rows)
    with Path('mutation-survivors.tsv').open() as file:
        reasons = {(r['file'], r['line'], r['before'], r['after']): r['reason']
                   for r in csv.DictReader(file, delimiter='\t')}
    survivors = []
    regressions = []
    for row in rows:
        if row['result'] != 'refused':
            assert row['result'].lower() == 'survived'
            key = (row['file'], row['line'], row['was'], row['became'])
            if key == ('emit.lsrk', '252', '<', '<='):
                regressions.append('test_op_codegen_limit_capacity')
                continue
            assert reasons[key].strip()
            survivors.append(dict(line=row['line'], reason=reasons[key]))
    return {
        'compiler_pin': json.loads((s/'tools.json').read_text())['compiler_pin'],
        'refused': len(rows)-len(survivors)-len(regressions), 'equivalent': survivors,
        'regressions': regressions,
        'sha256': {str(path): hashlib.sha256(path.read_bytes()).hexdigest() for path in inputs},
    }


def verify_build_samples():
    results = {}
    for name in ('schema', 'emit'):
        result = sample(name)
        assert result == json.loads(Path(f'oracle/{name}-sweep.json').read_text()), name
        results[name] = {'refused': result['refused'], 'equivalent': len(result['equivalent']),
                         'regressions': result['regressions']}
    return results


if __name__ == '__main__':
    for name in ('schema', 'emit'):
        Path(f'oracle/{name}-sweep.json').write_text(json.dumps(sample(name), indent=2)+'\n')
