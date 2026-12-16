"""Keep complete reachable definitions from the production join for parity."""
from pathlib import Path
import re,sys
abi=sys.argv[-1]=='--abi'
if abi:sys.argv.pop()
source='\n'.join(Path(p).read_text() for p in sys.argv[1:])
pieces=re.split(r'(?=^(?:pub )?fn \w+\(|^(?:pub )?(?:record|sum|const|owner) \w+)',source,flags=re.M)
names={}
for piece in pieces[1:]:
    name=re.match(r'(?:pub )?\w+ (\w+)',piece)[1]
    assert name not in names,name
    names[name]=piece.replace('@export_abi','')
keep=set()
todo=[key for key in names if key.startswith('test_cs_')]
roots=['cs_is_retired','cs_is_slate_legacy','cs_apply_edits','cs_retired_edits','cs_migrate','cs_mg_press']
if abi:todo=roots.copy()
while todo:
    name=todo.pop()
    if name in keep:continue
    keep.add(name)
    todo.extend(set(re.findall(r'\b\w+\b',names[name])) & names.keys()-keep)
assert keep
for name,body in names.items():
    if name in keep:
        if abi and name in roots:print("@export_abi")
        print(body)
