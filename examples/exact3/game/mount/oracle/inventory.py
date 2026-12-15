"""Check physical line counts and uniqueness of the crate inventory."""
import csv, os
from pathlib import Path

def check():
    rust=Path(os.environ["RUST_TREE"])
    with Path("coverage.csv").open() as data:
        rows=list(csv.DictReader(data))
    paths={r['rust_path'] for r in rows}
    assert len(paths)==len(rows)
    source={(p.relative_to(rust)).as_posix() for p in (rust/'game/mount').rglob('*.rs')}
    assert paths==source,paths^source
    counts={}
    for r in rows:
        name=r['rust_path']
        size=(rust/name).read_bytes().count(b'\n')
        assert size==int(r['rust_lines']),name
        if '/tests/' in name: assert r['status'] in ('replayed','partial','untouched')
        for target in r['k_paths'].split(): assert Path(target).exists(),target
        item=counts.setdefault(r['rung'],dict(files=0,lines=0))
        item['files']+=1
        item['lines']+=size
    return counts
