"""Join just the shared libm declarations used by the painter."""
from pathlib import Path
import re
from functools import lru_cache

@lru_cache
def source():
    decl={}
    for path in sorted(Path('vendor/base/libm').glob('*.lsrk')):
        s=path.read_text().replace('@export_abi','')
        for part in re.split(r'(?m)(?=^(?:pub )?(?:fn|const|record|sum) )',s)[1:]:
            name=re.match(r'(?:pub )?\w+ (\w+)',part)[1]
            assert name not in decl
            decl[name]=part
    roots={'base_sincosf','base_exp','base_hypotf'}
    todo=set(roots)
    seen=set()
    while todo:
        key=todo.pop()
        seen.add(key)
        todo.update((set(re.findall(r'\b\w+',decl[key])) & decl.keys())-seen)
    return '\n'.join(('@export_abi\n' if k in roots else '')+v for k,v in decl.items() if k in seen)+'\n'
