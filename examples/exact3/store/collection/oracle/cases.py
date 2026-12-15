"""Map the pinned Rust test declarations to the adapters' actual libtest output."""
from pathlib import Path
import re

def declarations(rust_tree, logs):
    base=rust_tree/'store/collection'
    modules={}
    declared=set()
    lines='\n'.join(path.read_text() for path in logs)
    passed=set(re.findall(r'^test (\S+) (?:- should panic )?\.\.\. ok$',lines,re.M))
    skipped=set(re.findall(r'^test (\S+) (?:- should panic )?\.\.\. ignored',lines,re.M))
    for path in sorted(base.rglob('*.rs')):
        rel=path.relative_to(base).as_posix()
        if rel.startswith('src/') and rel!='src/served_page/space_tests.rs': continue
        if rel.startswith('probe/') and rel!='probe/tests.rs': continue
        code=path.read_text()
        names=re.findall(r'#\[test\]\s*(?:#\[.*?\]\s*)*(?:pub )?fn (\w+)',code)
        assert len(names)==code.count('#[test]'),rel
        ok=[]
        ignored=[]
        for name in names:
            # The pin has unique leaf names in the collection test tree.
            assert name not in declared, (rel,name)
            declared.add(name)
            def matches(group):
                return [x for x in group if x.split('::')[-1]==name]
            if matches(passed): ok.append(name)
            elif matches(skipped): ignored.append(name)
            else: raise AssertionError((rel,name))
        modules[rel]=dict(passed=len(ok),ignored=ignored)
    return modules


def inventory(rust_tree,stock,adapter):
    """Check the pin's actual file list, wc -l and every test module's bytes."""
    import csv
    from collections import Counter
    with Path('coverage.csv').open() as f:
        rows=list(csv.DictReader(f))
    index={r['rust_path']:r for r in rows}
    paths={p.relative_to(rust_tree).as_posix() for p in (rust_tree/'store/collection').rglob('*.rs')}
    assert len(rows)==len(index) and paths==index.keys()
    files=Counter()
    lines=Counter()
    for rel,row in index.items():
        raw=(rust_tree/rel).read_bytes()
        count=raw.count(b'\n')
        assert count==int(row['rust_lines']),rel
        status=row['status']
        assert (status=='replayed')==(row['kind']=='test'),rel
        if status=='replayed':
            assert raw==(stock/rel).read_bytes()==(adapter/rel).read_bytes(),rel
        assert all(Path(name).is_file() for name in row['k_paths'].split()),rel
        files[status]+=1
        lines[status]+=count
    return dict(files=files,lines=lines)
