"""Collect counts only after all checks completed successfully."""
import csv
import json
from pathlib import Path
from common import work, env

path = Path('evidence.json')
report = json.loads(path.read_text())
assert report['compiler'] == env['K_PIN'] and report['rust'] == env['EXACT3_PIN']
extra = json.loads((work / 'supplement.json').read_text())
more = json.loads((work / 'more.json').read_text())
for name in ['named', 'build']:
    report['rung1'][name] = extra[name]
report['rung2'].update(
    tests=extra['replay'], arms=extra['arms'], named_cases=extra['examples'],
    wasm={k: extra['worker'][k] for k in ['calls', 'effects']},
    units=dict(zip(['errors','free','held'], more['unit_counts'])))
report['rung3']['bypass_refused'] = extra['bypass_refused']
report['commands'].extend(extra['commands'] + more['commands'])
sweeps = {}
for source in sorted(Path('.').glob('*.lsrk')):
    log = Path('oracle/mutations') / (source.stem + '.tsv')
    lines = source.read_text().splitlines()
    with log.open() as f:
        rows = list(csv.DictReader(f, delimiter='\t', quoting=csv.QUOTE_NONE))
    assert rows
    for row in rows:
        assert row['result']=='refused', row
        assert row['source'].strip()==lines[int(row['line'])-1].strip(),row
    sweeps[source.name]=len(rows)
report['recorded_sweeps'] = dict(seed=31,maximum_per_file=6,refused=sweeps)
path.write_text(json.dumps(report,indent=2)+'\n')
print('Evidence written', report['rung1'],report['rung2'], report['rung3'])
