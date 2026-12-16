"""Cross-check the two runs, coverage inventory and integration evidence."""
import csv
import hashlib
import json
import os
import runtime, inputs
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
assert all(Path(f).read_bytes().count(b'\n') <= 1500 for f in sources)
tests=inputs.replay(Path('oracle/inputs.txt').read_text())+'\n'.join(
    Path('oracle',name+'.lsrk').read_text() for name in ('clock','seed','guards'))
integration=evidence['rung3']
integration['reachability']=runtime.validate(integration['abi'], tests)
assert set(integration['suite_calls']) <= {n for row in integration['abi'].values() for n in row['observed']}
assert len(integration['private_probe']['values'])==5
# R9 per adapter entry: each entry that calls K adds a call only it makes and
# the suites observe, or it is a named gap in oracle/r9-gaps.tsv.
import entries
assert set(integration['suite_calls'])==set(Path('oracle/abi-observed.txt').read_text().split())
r9=entries.audit(rust/'game', set(integration['suite_calls']))
gaps={tuple(line.split('\t')[:2]) for line in Path('oracle/r9-gaps.tsv').read_text().splitlines()}
assert {(row['file'],' '.join(row['calls'])) for row in r9['unrefused']}==gaps, r9['unrefused']
assert r9['refused']+len(gaps)==r9['calling']
evidence['r9']=dict(entries=r9['entries'],calling=r9['calling'],support=r9['support'],
                    refused=r9['refused'],gaps=sorted(' '.join(g) for g in gaps))
assert evidence['compiler']==(os.environ.get('K_PIN') or os.environ['LASER_PIN'])
assert evidence['rustc'].startswith('rustc ')
# slots.lsrk is the view index owner, built alone with --owner (oracle/slots.py).
owners = {Path('slots.lsrk')}
assert set(Path('.').glob('*.lsrk')) - owners <= set(map(Path, sources))
assert evidence['slots']['replay'].startswith('slots: ') and ' steps agree' in evidence['slots']['replay']

with Path('coverage.csv').open() as file:
    rows = list(csv.DictReader(file))
paths = {r['rust_path'] for r in rows}
files = {str(f.relative_to(rust)) for f in (rust/'game/session').rglob('*.rs')}
assert files == paths and len(paths) == len(rows) and len(rows) > 0, files ^ paths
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
gen = evidence['rung2']['generated']
assert isinstance(gen['seed'], int)
for key in ('settings_decode', 'origin_decode', 'report_bytes', 'refusal_format'):
    assert gen[key]['total'] >= 1_000_000, (key, gen[key])
assert gen['report_paint']['width_2pow24_plus_1'] and gen['report_paint']['total'] >= 10_000
assert gen['clock_differential']['carry_witness'] and gen['clock_differential']['traces'] >= 100_000
for package in ('exact-game-session', 'exact-game-hosted'):
    stock = evidence['rung3']['stock'][package]
    assert stock['passed'] > 0 and stock['ignored'] == 0, (package, stock)
    assert evidence['rung3'][package] == stock, (package, evidence['rung3'][package], stock)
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

# R13: Verify every vendored copy of shared base code matches the newest snapshot.
base_snaps = sorted(
    p for p in Path('../../base/snapshot').iterdir()
    if p.is_dir() and p.name.isdigit()
)
assert base_snaps, 'no published base snapshots found'
latest_snap = base_snaps[-1].name
vendored_base = []
for path in sorted(Path('vendor').rglob('*.lsrk')):
    parts = path.parts
    for idx in range(len(parts) - 1):
        if parts[idx] == 'vendor' and parts[idx + 1] == 'base':
            rel_parts = parts[idx + 2:]
            if len(rel_parts) >= 2 and rel_parts[0] == 'snapshot' and rel_parts[1].isdigit():
                rel_parts = rel_parts[2:]
            vendored_base.append((path, Path(*rel_parts)))
            break
assert vendored_base, 'no vendored base files found'
base_evidence = {}
for path, rel in vendored_base:
    data = path.read_bytes()
    matched = [
        snap.name for snap in base_snaps
        if (snap / rel).is_file() and (snap / rel).read_bytes() == data
    ]
    print(f'Vendored base {path}: snapshots={matched} (latest={latest_snap})', flush=True)
    assert matched, f'private fork of base file: {path}'
    assert latest_snap in matched, f'stale base file {path}: matches {matched}, latest is {latest_snap}'
    base_evidence[str(path)] = dict(
        snapshots=matched,
        latest=latest_snap,
        sha256=hashlib.sha256(data).hexdigest(),
    )
evidence['base_snapshots'] = base_evidence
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
implementations={file for file in sources if '/' not in file and file!='types.lsrk'}
assert implementations==set(integration['abi'])
limits=json.loads(Path('oracle/kmutate/possible.json').read_text())
implementations|={str(p) for p in owners}
assert set(limits)==implementations
seen=set()
samples={}
for name in sorted(implementations):
    path=Path(name)
    table=Path('oracle/kmutate')/(path.stem+'.tsv')
    with table.open() as f:
        trials=list(csv.DictReader(f, delimiter='\t'))
    assert len(trials)==min(40,limits[name]) and trials, path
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
    samples[name]=dict(table=str(table),possible=limits[name],sha256=hashlib.sha256(path.read_bytes()).hexdigest(),
                       refused=results['refused'],equivalent=results['SURVIVED'])
assert seen==set(equivalent)
# A recorded sweep holds while what its command tests is unchanged: the K file,
# the K it joins, its vectors and guards, and the compiler pin. Each table's
# hash is recomputed here in place of a new sweep.
import subprocess
hashes=json.loads(Path('oracle/kmutate/hashes.json').read_text())
assert set(hashes)==implementations, set(hashes)^implementations
for name in sorted(implementations):
    stem=Path(name).stem
    cmd=['python3','-B','oracle/slots.py','--hash'] if stem=='slots' else ['python3','-B','oracle/recheck.py',stem,'--hash']
    now=subprocess.run(cmd,check=True,text=True,stdout=subprocess.PIPE).stdout.strip()
    assert now==hashes[name]['sha256'], f'{name}: its K, vectors or pin changed since the recorded sweep; sweep it again'
    samples[name]['swept_pin']=hashes[name]['pin']
evidence['kmutate']=dict(command='./check.sh kmutate MODULE',samples=samples,
                        explanations='mutation-survivors.tsv',
                        refused=sum(x['refused'] for x in samples.values()),
                        equivalent=sum(x['equivalent'] for x in samples.values()))
print('Verified',len(samples),'implementation samples and',len(seen),'explained changes')
proof.write_text(json.dumps(evidence, indent=2)+'\n')
print('Verified', len(rows), 'file rows and', len(guards['mutations']) +
      len(evidence['rung2']['witnesses']), 'distinctly labelled mutation runs')
print('Evidence in',proof)
