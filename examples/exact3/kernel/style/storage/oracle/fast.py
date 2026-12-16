"""Replay the affected stock fixture in a kmutate copy, without Cargo."""
import os
import sys
import re
from pathlib import Path
from run import code, focused

name, = sys.argv[1:]
wanted={'basis': ['basis'], 'fields': ['fields','field_guard'],
        'resolved': ['resolved','resolved_guard']}[name]
body=focused()
entries=re.findall(r'(?ms)^@export_abi\nfn test_ks_storage_(\w+)\(\) -> bool:\n((?:\t[^\n]*\n)+)',body)
cases={key:part for key,part in entries}
assert set(wanted)<=cases.keys()
source=code()
if name=='resolved':
    source+=re.search(r'(?m)^const KS_ST_RESOLVED: .*$',body)[0]+'\n'
if name=='fields':
    for key in ('FIELDS','NUMBERS'):
        source+=re.search(r'(?m)^const KS_ST_'+key+r': .*$',body)[0]+'\n'
for key in wanted:
    source+='\n@export_abi\nfn test_ks_storage_'+key+'() -> bool:\n'+cases[key]
path=Path(os.environ['KMUTATE_ROOT'])/'storage_fast.lsrk'
path.write_text(source)
laser=os.environ['LASER']
os.execvp(laser,[laser,'test',str(path),'--json'])
