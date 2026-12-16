from pathlib import Path
import sys
import shutil

here = Path(__file__).resolve().parents[1]
root = here.parent
sys.path.insert(0,str(root/'oracle'))
from join import library, joined, import_records
from shared import stage_bindings, PLAN_ROWS

siblings=[root/'shared/views.lsrk',root/'shared/messages.lsrk',root/'shared/occurrences.lsrk', root/'vendor/contract/syntax/shared/document.lsrk',
          root/'vendor/contract/types/shared/inferred.lsrk']
modules=['text.lsrk','types.lsrk','bindings.lsrk']+[p.name for p in siblings]

def assemble(work):
    shutil.copyfile(root/'types.lsrk',work/'types.lsrk')
    shutil.copyfile(root/'vendor/base/text.lsrk',work/'text.lsrk')
    for path in siblings: shutil.copyfile(path,work/path.name)
    stage_bindings(root,work)
    imports=[]
    chunks=[library(syntax=True)]
    for group in [root/'tags',here]:
        chunks.extend(joined(group/path).expandtabs(2) for path in
                      (group/'sources.txt').read_text().splitlines())
    for name in (here/'sources.txt').read_text().splitlines():
        if name.startswith('vendor/'): continue
        for line in (here/name).read_text().splitlines():
            if line.startswith('from ') and line not in imports: imports.append(line)
    from motion import provider
    base='\n'.join(chunks)
    return '\n'.join(imports)+'\n'+import_records(base+'\n'+provider(here,base))

def wasm_join(source):
    # The lead's aggregate joins these same bodies into the owner.
    # Cross-module arena loans disallow Wasm stack-size linker flags.
    imports=[]
    body=[]
    for line in source.splitlines(True):
        if line.startswith('from "types.lsrk"'): imports.append(line)
        elif not line.startswith('from '): body.append(line)
    files=[root/'vendor'/(name+'.lsrk') for name in PLAN_ROWS]
    files.extend(siblings+[root/'shared/bindings.lsrk'])
    return ''.join(imports)+'\n'.join(joined(p).expandtabs(2) for p in files)+'\n'+''.join(body)

if __name__=='__main__':
    work=Path(sys.argv[1])
    (work/'joined.lsrk').write_text(assemble(work))
