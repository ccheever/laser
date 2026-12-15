"""Exercise derives with the published expressions, lower and plan functions."""
import os
import runpy
import re
import subprocess
from pathlib import Path

def combined(work):
    out=work/'combined'
    out.mkdir(exist_ok=True)
    root=Path.cwd()
    try:
        os.chdir('../expressions')
        deps=runpy.run_path('oracle/join.py')['join'](out)
    finally:
        os.chdir(root)
    ours=(work/'webderives.lsrk').read_text()
    base=(out/'text.lsrk').read_text()
    lines=[re.search(r'(?m)^pub fn base_compare\([^\n]*(?:\n\t[^\n]*)*',base)[0]]
    imports={}
    for line in (deps+'\n'+ours).splitlines():
        if not line.startswith('from '):
            lines.append(line)
            continue
        module,names=line.split(' import ')
        for name in map(str.strip,names.split(',')):
            if name in ('base_validate','base_compare'):continue
            imports.setdefault(module,set()).add(name)
    source=out/'webjoined.lsrk'
    source.write_text('\n'.join([m+' import '+', '.join(sorted(v)) for m,v in imports.items()]+lines)+'\n')
    return source

if __name__=='__main__':
    path=combined(Path(os.environ['TMPDIR']))
    subprocess.run([os.environ['LASER'],'build',path,'--release','--lean','--static-lib',path.with_suffix('.a')],check=True)
