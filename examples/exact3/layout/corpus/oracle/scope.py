"""Shared per-path coverage audit for the gate and report."""
import csv
from pathlib import Path


def coverage(groups):
    """Require one owner per path. Keep the pinned LOC even on partial rows."""
    scope={r['rust_path']:r for r in csv.DictReader(
        Path('scope.tsv').read_text().splitlines(),delimiter='\t')}
    claims={}
    for group in groups:
        name=group['group']
        source=Path('coverage.csv') if name=='frames' else Path(name)/'coverage.csv'
        if not source.is_file(): continue
        for row in csv.DictReader(source.read_text().splitlines()):
            path=row['rust_path']
            assert path in scope and int(row['rust_lines'])==int(scope[path]['rust_lines']),path
            rung=int(row['rung'])
            assert 0<=rung<=4
            rank=(rung,row['status'] in ('replayed','complete'))
            assert scope[path]['group']==name and row['kind']==scope[path]['kind'],(path,name)
            assert path not in claims,('duplicate coverage',path)
            claims[path]=(rank,row['status'],name)
        assert {p for p,v in claims.items() if v[2]==name}==set(group['paths'].split(',')),name
    by_rung={str(r):dict(files=0,lines=0) for r in range(5)}
    by_status={}
    for path,info in scope.items():
        rank,status,_=claims.get(path,((0,False),'untouched',info['group']))
        for counts in (by_rung[str(rank[0])],by_status.setdefault(status,dict(files=0,lines=0))):
            counts['files']+=1
            counts['lines']+=int(info['rust_lines'])
    return dict(scope=len(scope),claimed=len(claims),rungs=by_rung,status=by_status)
