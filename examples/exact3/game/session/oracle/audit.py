"""Cross-check the two runs, coverage inventory and integration evidence."""
import csv
import hashlib
import json
import os
from collections import Counter
from pathlib import Path

rust = Path(os.environ['RUST_TREE'])
results=Path(os.environ['SESSION_RESULTS'])
proof = results/'evidence.json'
evidence = json.loads(proof.read_text())
guards = json.loads((results/'guards.json').read_text())
sources = Path('join').read_text().split()
from sources import joined
code = joined(sources)
digest = hashlib.sha256(code.encode()).hexdigest()
assert evidence['rung1']['source_sha256'] == digest == guards['source_sha256']
assert len(set(sources)) == len(sources)
assert all(len(Path(f).read_text().splitlines()) <= 1500 for f in sources)
assert set(Path('.').glob('*.lsrk')) <= set(map(Path, sources))

with Path('coverage.csv').open() as file:
    rows = list(csv.DictReader(file))
paths = {r['rust_path'] for r in rows}
files = {str(f.relative_to(rust)) for f in (rust/'game/session').rglob('*.rs')}
assert files == paths and len(paths) == len(rows) == 51, files ^ paths
for row in rows:
    file = rust / row['rust_path']
    assert file.read_bytes().count(b'\n') == int(row['rust_lines']), file
    assert row['notes'], file
    assert (row['kind']=='test') == (row['status'] in ['replayed','untouched']), row
    if row['status'] == 'untouched':
        assert row['rung'] == '0'
    else:
        assert row['k_paths'] and all(Path(f).is_file() for f in row['k_paths'].split()), file
        assert int(row['rung']) in (1, 2, 3), file

for path, witnesses in [('mutations', evidence['rung2']['witnesses']), ('guards', guards['mutations'])]:
    labels = [row.split('\t')[0] for row in Path('oracle', path+'.tsv').read_text().splitlines()]
    assert len(set(labels)) == len(labels) and set(labels) == set(witnesses)
assert evidence['rung2']['clock_rows'] == evidence['rung2']['clock_wasm']
for package, n in [('exact-game-session', 261), ('exact-game-hosted', 37)]:
    assert evidence['rung3'][package] == {'passed': n, 'ignored': 0}
assert evidence['rung3']['elapsed_level'] and evidence['rung3']['appkit_trace']
law=evidence['rung3']['report_law']
assert law['rust']==json.loads(Path('oracle/report-law.json').read_text())
for side in law.values():
    assert [r[0] for r in side['rows']]==[1024,8192]
    for n,c,m,total in side['rows']:
        limit=n*(n.bit_length()-1)
        assert c<=4*limit and m<=2*limit and total==c+m
    assert side['seed_moves']>20480
evidence['guards'] = guards
evidence['coverage'] = {key: dict(sorted(Counter(row[key] for row in rows).items()))
                        for key in ['status', 'rung', 'kind']}
# kmutate runs in its own private copies. Audit their source lines and
# classifications separately from the hand-selected runtime witnesses.
def fault_id(f):
    return tuple(f[k] for k in ('file','line','was','became'))

equivalent={}
with Path('mutation-survivors.tsv').open() as f:
    for entry in csv.DictReader(f, delimiter='\t'):
        key=fault_id(entry)
        assert key not in equivalent and entry['reason'].strip()
        equivalent[key]=entry['reason']
implementations={file for row in rows if row['status']=='complete'
                 for file in row['k_paths'].split()
                 if '/' not in file and file!='types.lsrk'}
seen=set()
samples={}
for name in sorted(implementations):
    path=Path(name)
    table=Path('oracle/kmutate')/(path.stem+'.tsv')
    with table.open() as f:
        trials=list(csv.DictReader(f, delimiter='\t'))
    assert len(trials)==40, path
    source=path.read_text().splitlines()
    results=Counter()
    for trial in trials:
        assert trial['file']==name
        assert trial['source']==source[int(trial['line'])-1].strip(), trial
        assert trial['result'] in ['refused','SURVIVED'],trial
        if trial['result']=='SURVIVED':
            key=fault_id(trial)
            assert key in equivalent,key
            seen.add(key)
        results[trial['result']]+=1
    samples[name]=dict(table=str(table),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),
                       refused=results['refused'],equivalent=results['SURVIVED'])
assert seen==set(equivalent)
evidence['kmutate']=dict(command='./check.sh kmutate MODULE',samples=samples,
                        explanations='mutation-survivors.tsv',
                        refused=sum(x['refused'] for x in samples.values()),
                        equivalent=sum(x['equivalent'] for x in samples.values()))
print('Verified',len(samples),'implementation samples and',len(seen),'explained changes')
proof.write_text(json.dumps(evidence, indent=2)+'\n')
print('Verified', len(rows), 'file rows and', len(guards['mutations']) +
      len(evidence['rung2']['witnesses']), 'distinctly labelled mutation runs')
print('Evidence in',proof)
