"""Compile the transitive K declarations used by one group's mutation tests."""
import re
import sys
from pathlib import Path

path=Path(sys.argv[1])
text=path.read_text()
# Retain the exact source blocks, order, annotations and test roots. This
# is for isolated mutation runs only. The full check uses the entire join.
pattern=r'^(?:@\w+[^\n]*\n)*(?:pub )?(?:fn|record|sum|const) (\w+)'
starts=list(re.finditer(pattern,text,re.M))
blocks={}
for i,start in enumerate(starts):
    assert start[1] not in blocks,start[1]
    end=starts[i+1].start() if i+1<len(starts) else len(text)
    blocks[start[1]]=text[start.start():end]
pending=[k for k in blocks if k.startswith('test_')]
assert pending
used=set()
while pending:
    name=pending.pop()
    if name in used:continue
    used.add(name)
    pending.extend(set(re.findall(r'\b\w+\b',blocks[name])) & blocks.keys() - used)
path.write_text(''.join(body for name,body in blocks.items() if name in used))
