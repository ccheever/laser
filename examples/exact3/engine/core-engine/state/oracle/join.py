"""Link the reachable declarations from unchanged dependency snapshots.
The evaluator's private span is nominally distinct from the engine span.
"""
import re
from pathlib import Path

def declarations(text):
    return re.split(r'(?=^(?:(?:pub )?(?:record|fn|const|sum) ))',text,flags=re.M)

def deps(text):
    entries={}
    for path in sorted(Path('vendor').rglob('*.lsrk')):
        raw=path.read_text()
        if path.parent.name=='eval':
            raw=re.sub(r'\bCeSpan\b','CeEvalSpan',raw)
            raw=re.sub(r'\bce_valid\b','ce_state_utf8',raw)
        for block in declarations(raw)[1:]:
            key=re.match(r'(?:pub )?\w+ (\w+)',block)[1]
            block=block.split('\n@export_abi')[0]
            if key in ('ce_debug_leaf','ce_request_message'):
                block=block.replace('ce_debug_string(', 'ce_state_debug(')
            assert key not in entries,key
            entries[key]=re.sub(r"(?m)^(  )+",lambda m:"\t"*(len(m[0])//2),block)
    need=set()
    while True:
        names=set(re.findall(r'\b\w+\b',text)) & entries.keys() - need
        if not names: break
        need.update(names)
        text='\n'.join(entries[k] for k in names)
    return '\n'.join(v for k,v in entries.items() if k in need)

def join(files, tests=''):
    types=Path(__import__("os").environ.get("CE_TYPES","../types.lsrk")).read_text()
    body='\n'.join(Path(name+'.lsrk').read_text() for name in files)
    if 'refusal' in files:
        body=Path('support/escapes.lsrk').read_text()+'\n'+body
    if not tests and len(files)==4:
        assert Path('join.list').read_text().splitlines()==['support/prerequisites.lsrk','support/escapes.lsrk',*[name+'.lsrk' for name in files]]
        assert Path('support/prerequisites.lsrk').read_text()==support(body)
    return deps(body+tests)+'\n'+types+'\n'+body+'\n'

def support(body):
    return ('// Reachable dependency declarations from vendor, selected by oracle/join.py.\n'
            '// Two private names are qualified to coexist with paint and the engine.\n'
            +deps(body).strip()+'\n')
