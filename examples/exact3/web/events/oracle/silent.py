"""Preflight the same joined programs that laser verifies and executes."""
from collections import Counter
from pathlib import Path
import re,csv

def audit(body,replay):
    def scan(program):
        names=Counter(re.findall(r'(?m)^(?:pub )?(?:const|owner|sum|fn|record)\s+(\w+)',program))
        duplicates=[name for name,count in names.items() if count>1]
        assert not duplicates,duplicates
        needles=re.findall(r'\.eq_at\([^,\n]+,\s*([^)\n]+)',program)
        dynamic=[s for s in needles if not s.startswith('b"')]
        # The same-length negative tests cover the dynamic cases on this pin.
        assert sorted(dynamic)==sorted(['name','path','name']+(['text'] if program==replay else []))
        locals_=[int(w)*int(n)//8 for w,n in re.findall(r'FixedArray\[[ui](\d+),\s*(\d+)\]',program)]
        return dict(duplicates=duplicates,variable_needles=dynamic,
                    largest_numeric_array_bytes=max(locals_,default=0),
                    float32=len(re.findall(r'\bf32\b',program)),signed64_slices=program.count('Slice[i64]'))
    with Path('coverage.csv').open() as src:
        ours=[row['rust_path'] for row in csv.DictReader(src)]
    assert len(ours)==len(set(ours))
    for path in [Path('../coverage.csv'),*Path('..').glob('*/coverage.csv')]:
        if path.resolve()==Path('coverage.csv').resolve():continue
        with path.open() as stream:
            overlap=set(ours).intersection(r.get('rust_path') for r in csv.DictReader(stream))
        assert not overlap,(path,overlap)
    production=scan(body)
    tests=scan(replay)
    assert not tests['signed64_slices'] and not tests['float32']
    return dict(production=production,replay=tests,unique_web_paths=len(ours))
