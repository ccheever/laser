"""Bind both kinds of mutation results to their exact replay inputs."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import sys

root = Path(__file__).resolve().parent.parent
oracle = root/'oracle'
receipt = oracle/'sweep.json'
implementation = sorted(set(root.glob('*.lsrk')) - {root/'tests.lsrk'}) + sorted(root.glob('vendor/**/*.lsrk'))
inputs = implementation + [root/'tests.lsrk']
inputs += [oracle/name for name in ('replay.lsrk', 'vectors.lsrk', 'vectors.bin.gz',
           'wasm.cjs', 'probe.sh', 'mutate.py', 'sweep.py')]
if (oracle/'join.py').exists():
    inputs.append(oracle/'join.py')
else:
    inputs.extend([oracle/'main.rs', oracle/'Cargo.lock'])
pin = os.environ.get('K_PIN') or os.environ['LASER_PIN']
hashes = {str(p.relative_to(root)): hashlib.sha256(p.read_bytes()).hexdigest() for p in inputs}
survivors = root/'mutation-survivors.tsv'

def tab(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter='\t', quoting=csv.QUOTE_NONE))

def record(folder, log):
    result = dict(pin=pin, inputs=hashes, samples={}, retained=log.read_text().splitlines())
    for p in implementation:
        name = str(p.relative_to(root))
        sample = tab(folder/(p.stem+'.tsv'))
        assert len(sample) <= 40 and all(r['file']==name for r in sample)
        summary = (folder/(p.stem+'.log')).read_text()
        assert 'unchanged copy passed' in summary
        counts = re.search(r'(\d+) seeded, (\d+) refused, 0 timed out, (\d+) SURVIVED', summary)
        n, rejected, accepted = map(int, counts.groups())
        assert n == len(sample) == rejected + accepted
        fast = re.search(r'fast command refused (\d+)', summary)
        remaining = [[r['line'],r['was'],r['became']] for r in sample if r['result']=='SURVIVED']
        assert len(remaining)==accepted
        result['samples'][name] = dict(seeded=n, fast=int(fast[1]) if fast else 0,
                                        refused=rejected, survivors=remaining)
    return result

def verify(result):
    assert result['pin'] == pin, 'repeat sweeps on the new compiler'
    assert result['inputs'] == hashes, 'sweep inputs changed, see README.md'
    assert set(result['samples']) == {str(p.relative_to(root)) for p in implementation}
    actual = []
    for name, sample in result['samples'].items():
        assert sample['seeded'] == sample['refused'] + len(sample['survivors'])
        assert 0 <= sample['fast'] <= sample['refused'] <= 40
        actual.extend([[name]+row for row in sample['survivors']])
    documented = tab(survivors) if survivors.exists() else []
    assert all(r['reason'].strip() for r in documented)
    expected = [[r[k] for k in ['file','line','was','became']] for r in documented]
    assert sorted(actual)==sorted(expected), (actual,expected)
    plan, *rejections = result['retained']
    n = int(re.fullmatch(r'planned (\d+)',plan)[1])
    assert n > 0 and len(rejections) == n
    for i, row in enumerate(rejections,1):
        assert re.fullmatch(f'rejected {i} (replay|native)',row),row

if __name__ == '__main__':
    if len(sys.argv)==4 and sys.argv[1]=='--record':
        data = record(Path(sys.argv[2]), Path(sys.argv[3]))
        verify(data)
        receipt.write_text(json.dumps(data,indent=2)+'\n')
    else:
        data = json.loads(receipt.read_text())
        verify(data)
        print('\n'.join(data['retained']))
