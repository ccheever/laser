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
names=folder.joinpath('join.txt').read_text().splitlines()
if (folder/'oracle'/(stem+'_checks.lsrk')).exists(): names=[m+'.lsrk' for m in modules(stem)]
paths=[(copy if name==file else folder)/name for name in names]
probes=folder/'oracle'/(stem+'_checks.lsrk')
if probes.exists():
    tests=probes.read_text()
else:
    import lzma, json, runpy
    sys.argv[1:]=['definitions']
    lib=runpy.run_path('ledger/oracle/run.py')
    data=lzma.decompress((folder/'oracle/cases.jsonl.xz').read_bytes())
    tests=lib['suite'](list(map(json.loads,data.splitlines())))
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
if mode=='fast' and probes.exists():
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
