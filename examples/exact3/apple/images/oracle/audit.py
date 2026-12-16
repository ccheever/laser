"""Validate the seeded mutation records against the implementation and the known equivalent edits."""
import csv, hashlib, re
from pathlib import Path

def records(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t',quoting=csv.QUOTE_NONE))

def verify(folder=Path('oracle')):
    key=lambda row:tuple(row[k] for k in ('file','line','was','became'))
    expected={key(row) for row in records(Path('mutation-survivors.tsv')) if row['reason']}
    found=set()
    counts={}
    attempts={}
    plan={row['file']:row for row in records(Path('oracle/mutation-plan.tsv'))}
    pins={r['file']:r for r in records(Path('oracle/mutation-pins.tsv'))}
    assert pins.keys()==plan.keys()
    import mutation_inputs, os
    current=mutation_inputs.verify(pins)
    fresh=folder!=Path('oracle')
    for src in sorted(Path('.').glob('*.lsrk')):
        if src.name=='types.lsrk': continue
        pin=pins[src.name]
        assert re.fullmatch('[0-9a-f]{40}',pin['compiler'])
        assert hashlib.sha256(src.read_bytes()).hexdigest()==pin['sha256'],src
        assert hashlib.sha256((Path('oracle')/(src.name+'.tsv')).read_bytes()).hexdigest()==pin['report'],src
        lines=src.read_text().splitlines()
        rows=records(folder/(src.name+'.tsv'))
        attempts[src.name]=len(rows)
        assert 0<len(rows)==int(plan[src.name]['tried'])<=int(plan[src.name]['available']),src
        if folder!=Path('oracle'):
            archive=records(Path('oracle')/(src.name+'.tsv'))
            assert sorted(map(key,rows))==sorted(map(key,archive)),src
        for row in rows:
            assert row['file']==src.name and row['source'].strip()==lines[int(row['line'])-1].strip(),row
            if row['result']=='SURVIVED':
                found.add(key(row))
            else:
                assert row['result']=='refused',row
        counts[src.name]=sum(r['result']=='refused' for r in rows)
    assert found==expected,(found,expected)
    assert set(plan)==set(attempts)
    return dict(attempted=attempts,refused=counts,equivalent=len(found),
                matching_inputs=sorted(plan) if fresh else current,
                historical_attempts=0 if fresh else sum(n for file,n in attempts.items() if file not in current),
                compilers={name:os.environ['K_PIN'] if fresh else pins[name]["compiler"] for name in sorted(plan)})

if __name__=='__main__':
    import sys
    print(verify(Path(sys.argv[1])))

def inventory(tree,site):
    """Check line accounting and the unmodified fixtures before any diagnostic edits."""
    with Path('coverage.csv').open() as f:
        rows=list(csv.DictReader(f))
    crate=tree/'apple/images'
    names={str(p.relative_to(tree)) for p in crate.rglob('*.rs')}
    assert {r['rust_path'] for r in rows}==names and len(rows)==len(names)
    totals={}
    for row in rows:
        path=tree/row['rust_path']
        source=path.read_bytes()
        assert int(row['rust_lines'])==source.count(b'\n'),path
        assert all(Path(p).is_file() for p in row['k_paths'].split())
        copy=(site/path.relative_to(crate)).read_bytes()
        if row['kind']=='test':
            assert source==copy,path
        if path.name in ['export.rs','entries.rs','scene_bridge.rs']:
            marker=b'#[cfg(test)]' if path.name=='export.rs' else b'#[cfg(all(test,'
            assert source[source.index(marker):]==copy[copy.index(marker):],path
        entry=totals.setdefault(row['rung'],dict(files=0,lines=0,status={}))
        entry['files']+=1
        entry['lines']+=source.count(b'\n')
        by_status=entry['status']
        by_status[row['status']]=by_status.get(row['status'],0)+1
    return totals
