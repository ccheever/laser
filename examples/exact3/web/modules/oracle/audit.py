"""Source checks alongside actual compiler checks, before the replay builds."""
import csv, re
from collections import Counter
from pathlib import Path

def audit(body):
    code=re.sub(r'b"(?:[^"\\]|\\.)*"', 'LITERAL', body)
    code=re.sub(r'//.*','',code)
    names=Counter(re.findall(r'^(?:pub )?(?:fn|record|enum|const) (\w+)',code,re.M))
    assert names and max(names.values())==1, [n for n in names if names[n]>1]
    assert not re.search(r'\bf32\b|\bSlice\[i64\]|\d+\.\d+', code)
    arrays=re.findall(r'FixedArray\[(\w+), *(\d+)\]',code)
    sizes=[int(n)*dict(u8=1,u32=4,u64=8).get(t,128) for t,n in arrays]
    assert max(sizes)<16384,arrays
    dynamic=[line.strip() for line in code.splitlines() if '.eq_at(' in line and ',LITERAL)' not in line.replace(' ','')]
    own={r['rust_path'] for r in csv.DictReader(open('coverage.csv'))}
    all_rows=Counter(r.get('rust_path') for p in Path('..').glob('*/coverage.csv') for r in csv.DictReader(p.open()))
    assert all(all_rows[p]==1 for p in own)
    return dict(declarations=len(names),largest_local_upper_bound=max(sizes),
                variable_needles=dynamic,unique_paths=len(own))
