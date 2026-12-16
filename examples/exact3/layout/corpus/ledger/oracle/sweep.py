"""Replay fixed cases reachable from one changed function, then its file."""
import os
from pathlib import Path
import re
import sys
import tempfile

stem,mode=sys.argv[1:]
folder=Path('ledger')
file=stem+'.lsrk'
copy=Path(os.environ['KMUTATE_ROOT'])
# Both workers must use different check.OUT and compiler temporary paths.
tmp=tempfile.TemporaryDirectory()
os.environ['TMPDIR']=tmp.name
from check import join, test
from inputs import imports

from provenance import modules
paths=[(copy if m==stem else folder)/(m+'.lsrk') for m in modules(stem)]
tests=(folder/'oracle'/(stem+'_checks.lsrk')).read_text()
if stem=='shape':
    import json, lzma
    from shape_vectors import shape_calls
    oracle=folder/'oracle'
    tests+='\n'+(oracle/'replay.lsrk').read_text().split('fn lcl_test_cli(')[0]
    with lzma.open(oracle/'cases.jsonl.xz') as vectors:
        for i,(tag,*args) in enumerate(map(json.loads,vectors)):
            if tag!='shape': continue
            # One-node boundaries and the image-child fixture are cheap.
            # Larger generated trees remain in the full fallback.
            if mode=='fast' and len(args[0])>16: continue
            for j,call in enumerate(shape_calls(args)):
                tests+=f'pub fn test_lc_vector_{i}_{j}() -> bool:\n\tfacets fuel\n\treturn {call}\n'
all_code=imports+join(paths)+'\n'+tests
blocks=re.split(r'(?m)(?=^(?:pub )?(?:fn |record |sum |const ))',re.sub(r'(?m)^@export_abi\n','',all_code))
funcs={}
header=[]
for s in blocks:
    m=re.match(r'(?:pub )?fn (\w+)\(',s)
    if m: funcs[m[1]]=s
    else: header.append(s)
deps={n:set(re.findall(r'\b(\w+)\b',body)) & funcs.keys() for n,body in funcs.items()}
original=(folder/file).read_text()
affected=set(re.findall(r'(?m)^(?:pub )?fn (\w+)\(',original))
if mode=='fast':
    changed=(copy/file).read_text()
    if original!=changed:
        at=next(i for i,(l,r) in enumerate(zip(original,changed)) if l!=r)
        enclosing=re.findall(r'(?m)^(?:pub )?fn (\w+)\(',original[:at])
        if enclosing: affected={enclosing[-1]}
while True:
    more={n for n in deps if deps[n]&affected}-affected
    if not more: break
    affected.update(more)
keep={n for n in affected if n.startswith('test_lc_')}
count=len(keep)
assert count>0
while True:
    more=set().union(*(deps[n] for n in keep))-keep
    if not more: break
    keep.update(more)
code='\n'.join(header+[s for n,s in funcs.items() if n in keep])
print(test(code,count))
