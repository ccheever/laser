"""Verify retained kmutate results without requiring Git in an exported tree.

The historical key in mutation-pins.tsv includes the original tree and pin.
The separate replay manifest prevents silently using a later checkout with
different implementations, dependencies, vectors or results.
"""
from pathlib import Path
from collections import Counter
import csv, hashlib, json, sys

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def rows(path):
    with path.open() as stream:
        return list(csv.DictReader(stream, delimiter='\t'))

def implementations():
    return list(Path().glob('*.lsrk')) + list(Path('shared').rglob('*.lsrk'))

def manifest():
    inputs=[Path('mutation-pins.tsv'),Path('mutation-survivors.tsv')]
    # Include every vendor and oracle input, even unused shared K sources.
    inputs+=implementations()+list(Path('vendor').rglob('*.lsrk'))
    inputs+=[p for p in Path('oracle').rglob('*') if p.is_file() and '__pycache__' not in p.parts]
    return {str(p):digest(p) for p in sorted(inputs)}

def validate():
    path=Path('mutation-inputs.json')
    actual=manifest()
    expected=json.loads(path.read_text())
    changed=sorted(k for k in set(expected)|set(actual) if expected.get(k)!=actual.get(k))
    assert not changed,('changed sweep inputs or results',changed)
    pins=rows(Path('mutation-pins.tsv'))
    assert Counter(row['file'] for row in pins)==Counter(str(p) for p in implementations())
    def key(row):
        return tuple(row[k] for k in ('file','line','was','became'))
    reasons=rows(Path('mutation-survivors.tsv'))
    assert all(r['reason'].strip() for r in reasons)
    detected=Counter()
    summary={}
    for pin in pins:
        src=Path(pin['file'])
        lines=src.read_text().splitlines()
        log=rows(Path(pin['log']))
        for edit in log:
            assert edit['file']==str(src)
            assert edit['result'] in ('refused','SURVIVED'),edit
            assert lines[int(edit['line'])-1].strip()==edit['source'].replace('\t',' ').strip(),edit
            if edit['result']=='SURVIVED':
                detected[key(edit)]+=1
        summary[str(src)]=dict(compiler_pin=pin['compiler_pin'],inputs_sha256=pin['inputs_sha256'],
                               log_sha256=actual[pin['log']],seeded=len(log),
                               refused=sum(e['result']=='refused' for e in log))
    assert detected==Counter(key(row) for row in reasons)
    return dict(manifest_sha256=digest(path),historical=summary)

if __name__=='__main__':
    if sys.argv[1:]==['--record']:
        Path('mutation-inputs.json').write_text(json.dumps(manifest(),indent=2)+'\n')
    print(json.dumps(validate()))
