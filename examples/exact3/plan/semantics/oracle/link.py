"""Add reachable codec declarations from the same shared production list."""
from pathlib import Path
import re
import sys

def codec(code, adapter):
    root=Path(__file__).resolve().parents[2]
    paths=sys.path[:]
    sys.path.insert(0,str(root/'codec/oracle'))
    from source import source
    sys.path[:]=paths
    entry='// plan_encode plan_structure plan_decode plan_schema_all_mask'
    if adapter:
        entry=(root/'codec/oracle/adapter/encode.lsrk').read_text()+'\n'+(root/'semantics/oracle/adapter/codec.lsrk').read_text()
    declarations=r'(?m)^(?:pub )?(?:fn|owner|const|record|sum) (\w+)'
    seen=set(re.findall(declarations,code))
    extra=source(entry)
    starts=list(re.finditer(declarations,extra))
    for i,m in enumerate(starts):
        if m[1] in seen: continue
        end=starts[i+1].start() if i+1<len(starts) else len(extra)
        block=extra[m.start():end].replace('@export_abi\n','')
        if '@export_abi\npub fn '+m[1]+'(' in entry: code+='\n@export_abi'
        code+='\n'+block
    return code
