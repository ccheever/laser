"""Replay every test that reaches the file selected by kmutate."""
import json, lzma, os, re, sys, runpy
from pathlib import Path
from check import join, test
from inputs import imports

folder=Path('ledger')
file=sys.argv.pop()
sys.argv[1:]=['definitions']
lib=runpy.run_path('ledger/oracle/run.py')
data=lzma.decompress((folder/'oracle/cases.jsonl.xz').read_bytes())
tests=lib['suite'](list(map(json.loads,data.splitlines())))
names=folder.joinpath('join.txt').read_text().splitlines()
paths=[(Path(os.environ['KMUTATE_ROOT']) if name==file else folder)/name for name in names]
all_code=imports+join(paths)+'\n'+tests
blocks=re.split(r'(?m)(?=^(?:pub )?(?:fn |record |sum |const ))',re.sub(r'(?m)^@export_abi\n','',all_code))
funcs={}
header=[]
for s in blocks:
    m=re.match(r'(?:pub )?fn (\w+)\(',s)
    if m: funcs[m[1]]=s
    else: header.append(s)
deps={n:set(re.findall(r'\b(\w+)\b',body)) & funcs.keys() for n,body in funcs.items()}
affected=set(re.findall(r'(?m)^(?:pub )?fn (\w+)\(',(folder/file).read_text()))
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
