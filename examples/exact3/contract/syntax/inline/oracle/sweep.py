"""Bind the most recent bounded sweep to its exact replay inputs."""
import csv, hashlib, json, os, sys
from pathlib import Path

group = Path(__file__).resolve().parents[1]
oracle = group/'oracle'
manifest = oracle/'sweep.json'
def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()
def inputs(files):
    return {
        'compiler':os.environ['K_PIN'],
        'files':{f:digest(group/f) for f in files},
        'replay':{f:digest(Path(f)) for f in ['lib.lsrk','queries.bin','names.txt']},
        'scripts':{f:digest(oracle/f) for f in ['join.sh','mutate.sh','wasm.js']},
        'samples':digest(oracle/'sweep.tsv'),
    }

if len(sys.argv)>1:
    files=sorted(sys.argv[1:])
    assert set(files)<=set((group/'sources.txt').read_text().splitlines())
    ledger=oracle/'sweep.tsv'
    rows=ledger.read_text().splitlines()
    rows=[line for line in rows if line.split('\t')[0] not in files]
    for f in files:
        samples=list(csv.DictReader(Path(f+'.tsv').open(),delimiter='\t'))
        assert samples and all(r['file']==f and r['result']=='refused' for r in samples),f
        rows.extend('\t'.join(r[k] for k in rows[0].split('\t')) for r in samples)
    ledger.write_text('\n'.join(rows)+'\n')
    manifest.write_text(json.dumps(inputs(files),indent=2)+'\n')
saved=json.loads(manifest.read_text())
actual=inputs(saved['files'])
for key in saved:
    assert actual[key]==saved[key], (key,'sweep inputs changed',actual[key],saved[key])
print('Checked sweep inputs for',len(saved['files']),'changed K files')
