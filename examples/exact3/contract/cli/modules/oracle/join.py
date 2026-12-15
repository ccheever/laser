"""Join the CLI sources with their referenced K declarations."""
from pathlib import Path
import re

def join():
    own='\n'.join(Path(f).read_text() for f in Path('sources.txt').read_text().splitlines())
    base=Path('vendor/base')
    paths=[Path('../shared.lsrk')]+[base/(f+'.lsrk') for f in ('fields','radix','number','text','pull','json')]
    paths+=[Path('vendor/syntax/shared.lsrk'),*sorted(Path('vendor/syntax/lex').glob('*.lsrk'))]
    for directory in ['num','color','svg-parse','kernel/style/colors','base/libm']:
        paths+=sorted((Path('vendor')/directory).glob('*.lsrk'))
    pattern=re.compile(r'(?m)^(?:@export_abi\n)?(?:pub )?(?:fn|record|const|sum) (\w+)')
    skip=re.compile(r'b?"(?:\\.|[^"\\])*"|//[^\n]*')
    def names(s):
        return set(re.findall(r'\b[A-Za-z_]\w*\b',skip.sub('',s)))
    declarations={}
    for path in paths:
        s=path.read_text()
        matches=list(pattern.finditer(s))
        for i,m in enumerate(matches):
            end=matches[i+1].start() if i+1<len(matches) else len(s)
            declarations[m[1]]=s[m.start():end].replace('@export_abi\n','')
    used=names(own)
    todo=list(used)
    while todo:
        extra=names(declarations.get(todo.pop(),''))-used
        todo.extend(extra)
        used.update(extra)
    deps='\n'.join(s for k,s in declarations.items() if k in used)
    deps=re.sub(r'(?m)^(?:  )+',lambda m:'\t'*(len(m[0])//2),deps)
    return deps+'\n'+own

if __name__=='__main__':
    print(join())
