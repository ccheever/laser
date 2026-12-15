"""Reject silent source hazards before building the standalone K artifact."""
from pathlib import Path
import collections, re, sys
text=Path(sys.argv[1]).read_text()
counts=collections.Counter(re.findall(r'(?m)^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)',text))
assert max(counts.values())==1, [k for k in counts if counts[k]>1]
for line in text.splitlines():
    if '.eq_at(' in line:
        assert not re.search(r'\.eq_at\([^,]+,\s*(?!\s|b")',line),line
    assert 'Slice[i64]' not in line and 'arena_new(' not in line, line
peak=0
for body in re.split(r'(?m)^(?:pub )?fn ',text):
    local=sum(int(width)*int(n)//8 for width,n in re.findall(r'FixedArray\[[uif](\d+),\s*(\d+)\]',body))
    peak=max(peak,local)
assert peak<32768,peak
print(len(counts),'distinct declarations, largest fixed arrays per function',peak,'bytes')
