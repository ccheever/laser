"""Bind the most recent bounded sweep to its exact replay inputs."""
import csv, hashlib, json, os, sys
from pathlib import Path

group = Path(__file__).resolve().parents[1]
oracle = group/'oracle'
manifest = oracle/'sweep.json'
previous = oracle/'cache-sweep.json'
assert json.loads(previous.read_text())['previous']==hashlib.sha256((oracle/'expansion-sweep.json').read_bytes()).hexdigest()
sources = (group/'sources.txt').read_text().splitlines()
base = group.parent/'vendor/base'
def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()
def inputs(files, earlier):
    prefixes={}
    for f,n in earlier.items():
        prefixes[f]=dict(bytes=n,sha256=hashlib.sha256(Path(f).read_bytes()[:n]).hexdigest())
    return {
        'compiler':os.environ['K_PIN'],
        'before_body_reply_regression':prefixes,
        'files':{f:digest(group/f) for f in files},
        'replay':{f:digest(Path(f)) for f in ['lib.lsrk','queries.bin','names.txt','vectors.lsrk']},
        'base':{str(f.relative_to(base)):digest(f) for f in sorted(base.rglob('*.lsrk'))},
        'previous':digest(previous),
        'retained':{f:digest(group/f) for f in sources if f not in files},
        'scripts':{f:digest(oracle/f) for f in ['join.sh','mutate.sh','wasm.js','replay.py','hashes.txt','names.txt','identity.lsrk']},
        'samples':digest(oracle/'sweep.tsv'),
    }

if len(sys.argv)>1:
    files=sorted(sys.argv[1:])
    assert set(files)<=set(sources)
    for name,sha in json.loads(previous.read_text())['files'].items():
        assert name in files or digest(group/name)==sha, name
    ledger=oracle/'sweep.tsv'
    rows=ledger.read_text().splitlines()
    rows=[line for line in rows if line.split('\t')[0] not in files]
    for f in files:
        samples=list(csv.DictReader(Path(f+'.tsv').open(),delimiter='\t'))
        assert samples and all(r['file']==f and r['result']=='refused' for r in samples),f
        rows.extend('\t'.join(r[k] for k in rows[0].split('\t')) for r in samples)
    ledger.write_text('\n'.join(rows)+'\n')
    earlier={f:Path(f+'.second').stat().st_size for f in ('queries.bin','vectors.lsrk','hashes.txt') if Path(f+'.second').exists()}
    for f,n in earlier.items():
        assert Path(f).read_bytes()[:n]==Path(f+'.second').read_bytes()
    manifest.write_text(json.dumps(inputs(files,earlier),indent=2)+'\n')
saved=json.loads(manifest.read_text())
actual=inputs(saved['files'],{f:r['bytes'] for f,r in saved['before_body_reply_regression'].items()})
rows=list(csv.DictReader((oracle/'sweep.tsv').open(),delimiter='\t'))
assert set(r['file'] for r in rows)==set(sources)
explanations=list(csv.DictReader((group/'mutation-survivors.tsv').open(),delimiter='\t'))
for r in rows:
    if r['result']=='SURVIVED':
        assert any((e['file'],e['line'],e['from'],e['to'])==(r['file'],r['line'],r['was'],r['became']) and e['reason'] for e in explanations),r
assert actual.keys()==saved.keys()
for key in saved:
    assert actual[key]==saved[key], (key,'sweep inputs changed',actual[key],saved[key])
print('Checked sweep inputs for',len(saved['files']),'changed K files')
