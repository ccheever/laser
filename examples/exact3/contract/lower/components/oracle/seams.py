"""Stage the lead's exact modules as siblings in scratch.

The parent join already includes the same definitions once. Only the
standalone library and isolated fault suites need to stage imports.
"""
import shutil
from pathlib import Path

modules=('occurrences','expansion','typed','classes')

def imports(parent,work,paths):
    names={name:[] for name in modules}
    for path in paths:
        for line in path.read_text().splitlines():
            if not line.startswith('from '): continue
            key=Path(line.split('"')[1]).stem
            if key not in names: continue
            for name in line.split(' import ')[1].split(', '):
                if name not in names[key]: names[key].append(name)
    if len(paths)>1:
        # The group library shares the expressions join with the folds.
        names['typed']=[]
    out='from "table.lsrk" import base_map_bytes\n' if len(paths)>1 else ''
    for module,items in names.items():
        if not items: continue
        file=module+'.lsrk'
        shutil.copyfile(parent/'shared'/file,work/file)
        out+=f'from "{file}" import '+', '.join(items)+'\n'
    if names['expansion']:
        shutil.copyfile(parent/'vendor/base/table.lsrk',work/'table.lsrk')
    if names['typed']:
        from shared import stage_expressions
        stage_expressions(parent,work)
    return out
