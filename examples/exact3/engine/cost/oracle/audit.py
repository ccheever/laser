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
# C layout of each shared numeric row (field offsets are also checked
# at compile time by the generated Rust binding).
widths={'EcCost':16, 'EcValue':16, 'EcFact':24, 'EcChange':24, 'EcDrain':32}
peak=0
for body in re.split(r'(?m)^(?:pub )?fn ',text):
    local=sum(int(width)*int(n)//8 for width,n in re.findall(r'FixedArray\[[uif](\d+),\s*(\d+)\]',body))
    records=sum(widths[t]*int(n) for t,n in re.findall(r'FixedArray\[(Ec\w+),\s*(\d+)\]',body))
    assert records<=4096
    local+=records
    peak=max(peak,local)
assert peak<32768,peak
print(len(counts),'distinct declarations, largest fixed arrays per function',peak,'bytes')
