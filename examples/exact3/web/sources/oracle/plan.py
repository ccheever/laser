"""Private ABI for five vendor entries. The original bodies are unchanged."""
from pathlib import Path
import re

def projection():
    files=sorted(path for tree in ('plan','engine') for path in (Path('vendor')/tree).rglob('*.lsrk'))
    files.append(Path('vendor/base/006/text.lsrk'))
    definitions={}
    for path in files:
        data=path.read_bytes()
        group=path.relative_to('vendor')
        origin=Path('../../base/snapshot/006/text.lsrk') if group.parts[0]=='base' else Path('../..')/group
        assert data==origin.read_bytes(),path
        src=data.decode()
        starts=list(re.finditer(r'^(?:@export_abi\n)?(?:pub )?(?:fn|record|const|sum) (\w+)',src,re.M))
        for i,m in enumerate(starts):
            end=starts[i+1].start() if i+1<len(starts) else len(src)
            assert m[1] not in definitions,m[1]
            definitions[m[1]]=src[m.start():end]
    exports={'plan_code_project','plan_code_decode','cp_orders','pa_placeholder','pa_value_bytes'}
    todo=exports.copy()
    needed=set()
    while todo:
        key=todo.pop()
        needed.add(key)
        todo.update((set(re.findall(r'\b\w+\b',definitions[key]))&definitions.keys())-needed)
    result=[]
    for key,body in definitions.items():
        if key in needed:
            if key in exports and body.startswith('fn '): body='pub '+body
            # Web already exports the same base ABI. Keep these two
            # helpers module-local so both archives can be linked on ELF.
            if key in ('base_validate','base_scalar'):
                body=body.replace('@export_abi\npub fn ','fn ',1)
            result.append(body)
    return '\n'.join(result)
