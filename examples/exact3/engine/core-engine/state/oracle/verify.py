"""Check line accounting, pins, source and snapshot identities."""
import csv,hashlib,os
from pathlib import Path

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def identity(rust,laser,run):
    pin=Path(os.environ.get('KPORT','.'))/'compiler-pin'
    if pin.exists():
        compiler=pin.read_text().strip()
    elif 'COMPILER_PIN' in os.environ:
        compiler=os.environ['COMPILER_PIN']
    else:
        compiler=run('git','rev-parse','HEAD',cwd=Path(laser).resolve().parents[2]).strip()
    rustc=run('rustc','--version').strip()
    assert rustc.startswith('rustc 1.100.1 '),rustc
    ref=os.getenv('EXACT3_PIN') or run('git','rev-parse','HEAD',cwd=rust).strip()
    assert len(compiler)==40
    rows=list(csv.DictReader(open('coverage.csv')))
    hashes={}
    for r in rows:
        path=rust/r['rust_path']
        assert path.read_bytes().count(b'\n')==int(r['rust_lines'])
        hashes[r['rust_path']]=digest(path)
    expected=dict(line.split()[::-1] for line in Path('oracle/sources.sha256').read_text().splitlines())
    assert expected==hashes and len(hashes)==len(rows)==4
    with open('../GROUPS.tsv') as f:
        owned=next(r for r in csv.DictReader(f,delimiter='\t') if r['group']=='state')
    assert set(hashes)==set(owned['paths'].split(','))
    return dict(exact3=ref,compiler=compiler,laser_sha256=digest(Path(laser)),rustc=rustc,
        sources=hashes,files=len(rows),lines=sum(int(r['rust_lines']) for r in rows))
