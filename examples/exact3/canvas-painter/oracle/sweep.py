"""Verify the recorded gradient sweep without rebuilding its faults."""
import csv, hashlib, json, os
from pathlib import Path

manifest=Path('oracle/gradient-sweep.json')
results=Path('oracle/gradient-sweep.tsv')

def inputs(pin):
    paths=set(Path('.').glob('*.lsrk'))
    paths.update(p for p in Path('vendor').rglob('*') if p.is_file())
    paths.add(Path('tables/debug.lsrk'))
    paths.update(Path('oracle')/name for name in (
        'mutate.py vectors.py replay.py harvest.py limits.py mutations.tsv '
        'scenes.bin callbacks.gz limits.gz solid.txt reasons.tsv replay.lsrk '
        'limits.lsrk private.lsrk edges.lsrk').split())
    paths.add(results)
    return dict(compiler=pin,sha256={str(p):hashlib.sha256(p.read_bytes()).hexdigest()
                                    for p in sorted(paths)})

def verify(pin):
    actual=inputs(pin)
    recorded=json.loads(manifest.read_text())
    assert actual==recorded, 'gradient sweep inputs changed, refresh its ledger'
    rows=list(csv.DictReader(results.read_text().splitlines(),delimiter='\t'))
    assert len(rows)==40 and all(row['file']=='gradient.lsrk' and row['result']=='refused' for row in rows)
    return dict(file=rows[0]['file'],refused=len(rows),manifest_sha256=hashlib.sha256(manifest.read_bytes()).hexdigest())

if __name__=='__main__':
    manifest.write_text(json.dumps(inputs(os.environ['K_PIN']),indent=2)+'\n')
    print(verify(os.environ['K_PIN']))
