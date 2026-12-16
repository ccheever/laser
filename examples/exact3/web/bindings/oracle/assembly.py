"""Joined definitions satisfy sibling function imports. Record imports stay."""
import re,os
from pathlib import Path

def assemble():
    paths=list(map(Path,Path('order').read_text().splitlines()))
    # Resolve the same peer as the lead join. The active decoder and our
    # existing plan imports must be byte-identical to share declarations.
    peer=Path(os.environ.get('WEB_BINDINGS_TYPES','../types.lsrk')).resolve().parent/'active'
    for name in ('types','entry','reader','code/layout','code/decode'):
        plan=Path('vendor/plan',name+'.lsrk')
        assert (peer/plan).read_bytes()==plan.read_bytes(),plan
    paths.insert(paths.index(Path('observe.lsrk')),peer/'walk.lsrk')
    names={p.name for p in paths}
    def unit(path):
        def imported(m):
            if m[1]=='types.lsrk' or m[1] not in names: return m[0]
            if path.name not in ('pull.lsrk','json.lsrk','symbols.lsrk','observe.lsrk'): raise ValueError(path)
            return ''
        return re.sub(r'^from "([^"]+)" import .*$',imported,path.read_text(),flags=re.M)
    body='\n'.join(map(unit,paths))
    # walk.lsrk also exports predicates using this private sibling helper.
    auth=(peer/'auth.lsrk').read_text()
    start=auth.index('fn web_active_index(')
    body+='\n'+auth[start:auth.index('\n\n',start)]+'\n'
    headers=[]
    for module in ('fields','types','file_map','style_parts'):
        pattern=rf'^from "{module}.lsrk" import (.*)$'
        imports=re.findall(pattern,body,re.M)
        if imports:
            names=dict.fromkeys(n for line in imports for n in line.split(', '))
            headers.append(f'from "{module}.lsrk" import '+', '.join(names))
        body=re.sub(pattern,'',body,flags=re.M)
    return '\n'.join(headers+[body])

def stage_shared(folder):
    import shutil
    shared=Path(os.environ.get('WEB_BINDINGS_TYPES','../types.lsrk')).resolve().parent/'shared'
    for module in ('file_map.lsrk','style_parts.lsrk'):
        shutil.copyfile(shared/module,folder/module)
