from pathlib import Path
import sys
import shutil

here = Path(__file__).resolve().parents[1]
root = here.parent
sys.path.insert(0,str(root/'oracle'))
from join import library, joined, import_records
from shared import stage_style_check
from job import plan

siblings=[root/'shared/views.lsrk',root/'shared/messages.lsrk',root/'shared/occurrences.lsrk', root/'vendor/contract/syntax/shared/document.lsrk',
          root/'vendor/contract/types/shared/inferred.lsrk']
modules=['style_check.lsrk','style_ops.lsrk','text.lsrk','types.lsrk']+[p.name for p in siblings]

def assemble(work):
    shutil.copyfile(root/'types.lsrk',work/'types.lsrk')
    shutil.copyfile(root/'vendor/base/text.lsrk',work/'text.lsrk')
    for path in siblings: shutil.copyfile(path,work/path.name)
    stage_style_check(root,work)
    shutil.copyfile(root/'shared/style_check.lsrk',work/'style_check.lsrk')
    imports=[]
    chunks=[library(syntax=True),plan(root),joined(here/'oracle/overlay.lsrk')]
    for group in [root/'tags',here]:
        chunks.extend(joined(group/path).expandtabs(2) for path in
                      (group/'sources.txt').read_text().splitlines())
    for name in (here/'sources.txt').read_text().splitlines():
        if name.startswith('vendor/') or name=='seams.lsrk': continue
        for line in (here/name).read_text().splitlines():
            if line.startswith('from ') and not line.startswith(('from "style_check.lsrk"','from "messages.lsrk"','from "admission.lsrk"','from "bindings.lsrk"','from "records.lsrk"')) and line not in imports: imports.append(line)
    from motion import provider
    base='\n'.join(chunks)
    source=base+'\n'+provider(here,base)
    body=[source,'\n',joined(root/'shared/style_check.lsrk')]
    # The lead stages values with base and the schema. Their declarations
    # already live in the flattened program. Keep each definition once.
    import re
    staged=(work/'style_ops.lsrk').read_text()
    starts=list(re.finditer(r'^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum) (\w+)',staged,re.M))
    present=set(re.findall(r'^(?:pub )?(?:fn|const|record|sum) (\w+)',source,re.M))
    for i,match in enumerate(starts):
        if match[1] not in present:
            end=starts[i+1].start() if i+1<len(starts) else len(staged)
            body.append('\n'+staged[match.start():end].expandtabs(2))
    imports=[s.replace("cl_view_add, cl_view_next","cl_view_add, cl_view_find, cl_view_next") for s in imports]
    from services import add_services
    result=add_services(joined(root/'shared/messages.lsrk')+'\n'+''.join(body),siblings)
    return '\n'.join(imports)+'\n'+import_records(result)

def wasm_join(source):
    # The lead's aggregate joins these same bodies into the owner.
    # Cross-module arena loans disallow Wasm stack-size linker flags.
    imports=[]
    body=[]
    for line in source.splitlines(True):
        if line.startswith('from "types.lsrk"'): imports.append(line)
        elif not line.startswith('from '): body.append(line)
    files=[p for p in siblings if p.name!='messages.lsrk']
    return ''.join(imports)+'\n'.join(joined(p).expandtabs(2) for p in files)+'\n'+''.join(body)

if __name__=='__main__':
    work=Path(sys.argv[1])
    (work/'joined.lsrk').write_text(assemble(work))
