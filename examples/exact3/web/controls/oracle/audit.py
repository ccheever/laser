"""Run on the actual joined source, including generated declarations."""
import re,collections
from pathlib import Path

def audit(src):
    names=re.findall(r'(?m)^(?:pub )?(?:fn|const|record|sum|owner|enum|type) (\w+)',src)
    dup=[n for n,k in collections.Counter(names).items() if k!=1]
    assert not dup,dup
    dynamic=[needle.strip() for needle in re.findall(r'\.eq_at\([^,]+,\s*([^)]*)\)',src)
             if not needle.lstrip().startswith('b"')]
    assert dynamic==['name'],dynamic
    assert 'test_web_controls_dynamic_needle' in Path('oracle/private.lsrk').read_text()
    assert not re.search(r'\bf32\b|Slice\[i64\]',src)
    arrays=re.findall(r'FixedArray\[(\w+),\s*(\d+)\]',src)
    return dict(declarations=len(names),variable_needles=dynamic,local_arrays=arrays)

def vendor(root):
    base=Path('../../base/snapshot')
    latest=max(p.name for p in base.iterdir() if p.name.isdigit())
    versions={p.relative_to(root).parts[0] for p in root.rglob('*.lsrk')}
    assert len(versions)==1
    version=versions.pop()
    names=[]
    for p in sorted(root.rglob('*.lsrk')):
        path=p.relative_to(root)
        assert path.parts[0]==version and p.read_bytes()==(base/path).read_bytes(),p
        assert p.read_bytes()==(base/latest/Path(*path.parts[1:])).read_bytes(),p
        names.append(str(path))
        print(p,'matches base',version,'and latest',latest,flush=True)
    assert names
    return version,names

def plans(work):
    import json
    expected={tuple(x):answer for _,x,answer in map(json.loads,Path('oracle/admit.jsonl').read_text().splitlines())}
    seen=set()
    calls=0
    for name in ['assigned','private']:
        for line in (work/(name+'.plans')).read_text().splitlines():
            x,answer=json.loads(line)
            key=tuple(x)
            assert key in expected, (name,'not captured',x)
            assert expected[key]==answer, (name,expected[key],answer)
            seen.add(key)
            calls+=1
    assert seen==set(expected), len(set(expected)-seen)
    return dict(calls=calls,distinct=len(seen))
