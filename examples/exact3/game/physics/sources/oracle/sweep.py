"""Verify mutation receipts without running a sweep on an unchanged file."""
import csv, hashlib, json, os, sys
from collections import Counter
from pathlib import Path

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def signature():
    # The slow secondary check reads the entire joined program and replay.
    paths={*Path('.').glob('*.lsrk'),*Path('vendor').rglob('*'),
           *Path('oracle').rglob('*.lsrk'),*Path('oracle').glob('*.bin'),
           Path('check.sh'),*(Path('oracle')/name for name in
           ['fast.py','join.py','run.py','vectors.py','overlay.py','wasm.js','suite.js','audit.sh','sweep.py'])}
    return dict(compiler=os.environ['K_PIN'],inputs={str(p):sha(p) for p in sorted(paths) if p.is_file()})

def verify():
    folder=Path('oracle/km/audit8')
    receipt=json.loads((folder/'inputs.json').read_text())
    current=signature()
    assert current==receipt['signature'], 'stale mutation input receipt'
    summary={}
    for name,h in receipt['results'].items():
        path=folder/name
        assert sha(path)==h,path
        with path.open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        assert 0<len(rows)<=40 and all(r['file']==path.stem+'.lsrk' for r in rows)
        counts=Counter(r['result'] for r in rows)
        assert not counts['timeout']
        summary[path.stem]=dict(counts)
    assert summary
    return dict(sha256=sha(folder/'inputs.json'),samples=summary)

if __name__=='__main__':
    dest=Path(sys.argv[1])
    result={p.name:sha(p) for p in sorted(dest.glob('*.tsv'))}
    assert result
    (dest/'inputs.json').write_text(json.dumps(dict(signature=signature(),results=result),indent=2)+'\n')
