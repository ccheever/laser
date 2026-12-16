import os, re, shutil, sys
from pathlib import Path
here = Path(__file__).resolve().parent
group = here.parent
lower = Path(os.environ.get("CD_LOWER", group.parent))
sys.path.insert(0,str(lower/'oracle'))
import join

def dependencies(name):
    for line in (here/'deps.txt').read_text().splitlines():
        provider,path=line.split('/',1)
        if provider==name:yield path

def join_group(path):
    names=(path/'sources.txt').read_text().split() if path==group else dependencies(path.name)
    return '\n'.join(join.joined(path/name).expandtabs(2) for name in names)
def library(work,combined=False):
    newest=sorted((lower.parents[1]/'base/snapshot').glob('[0-9][0-9][0-9]'))[-1]
    for name in ['fields','text','checksum','radix','cursor','number']:
        f=lower/'vendor/base'/(name+'.lsrk')
        assert f.read_bytes()==(newest/f.name).read_bytes(),f
    print('base',newest.name,flush=True)

    shutil.copyfile(lower/'types.lsrk',work/'types.lsrk')
    layout=lower/'warnings_layout'
    paths=[lower/'vendor/num'/(n+'.lsrk') for n in ('records','decimal','lib','writer','utf8','digits','text')]
    paths+=[layout/'vendor/contract/syntax/tree/spelling.lsrk']
    body=[join.library(syntax=True),*(join.joined(p).expandtabs(2) for p in paths),
          join_group(lower/'tags'),join_group(lower/'params'),join_group(layout),
          join_group(group)]
    if combined:
        # Keep one copy of each vendor module, with the parent colour
        # snapshot before the earlier content snapshot. These visitors
        # need additional math, schema and syntax modules.
        seen={str(p.relative_to(p.parents[1])) for p in paths if p.parent.name=='num'}
        seen.update('color/'+p.name for p in (group/'vendor/color').glob('*.lsrk'))
        seen.update('contract/syntax/'+s+'.lsrk' for s in join.syntax_parts+['tree/spelling'])
        # Counts borrows the same occurrence, type and syntax owners as
        # the standalone content build. Flatten them as the parent does.
        for folder,names in [
            ('shared','occurrences locals scope_walk facts syntax_index'),
            ('vendor/contract/types/shared','checked lexical checked_shapes inferred ternaries'),
            ('vendor/contract/syntax/shared','document')]:
            for part in names.split():
                body.append(join.joined(lower/folder/(part+'.lsrk')).expandtabs(2))
        for name in ['warnings_content','warnings_navigation']:
            directory=lower/name
            for rel in dependencies(name):
                if rel.startswith('vendor/'):
                    if rel[7:] in seen:continue
                    seen.add(rel[7:])
                if rel.startswith('vendor/base/'):
                    assert (directory/rel).read_bytes()==(newest/rel[12:]).read_bytes(),rel
                text=join.joined(directory/rel).expandtabs(2)
                if name=='warnings_content' and not rel.startswith('vendor/'):
                    text=re.sub(r'(?m)^(?<!@export_abi\n)pub fn cl_warnings_', '@export_abi\npub fn cl_warnings_',text)
                body.append(text)
    return newest.name,join.import_records('\n'.join(body))

