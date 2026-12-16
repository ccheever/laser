from pathlib import Path as P
import shutil

def stage(tmp, group=P.cwd()):
    for file in P('vendor/contract').glob('*.lsrk'):
        shutil.copy(file,tmp/file.name)
    shutil.copy(group.parent/"sanitize/sanitize.lsrk",tmp)
    shared=group.parent/'shared/file_map.lsrk'
    target=tmp/shared.name
    # The K loader rejects symbolic links. Stage the shared import beside
    # the generated entry, without maintaining a local source definition.
    target.unlink(missing_ok=True)
    import os, errno
    try: os.link(shared,target)
    except OSError as e:
        if e.errno!=errno.EXDEV: raise
        shutil.copyfile(shared,target)
    grants(tmp)
    imports={}
    lines=[]
    for p in sorted(P('.').glob('*.lsrk')):
        for line in p.read_text().splitlines():
            if line.startswith('from '):
                prefix,names=line.split(' import ')
                imports.setdefault(prefix,[]).extend(names.split(', '))
            else:
                lines.append(line)
    return '\n'.join([p+' import '+', '.join(dict.fromkeys(v)) for p,v in imports.items()]+lines)+'\n'

def grants(tmp):
    """Join the unchanged grants sources in their crate order as one side module."""
    import re
    order=P('vendor/grants/order').read_text().split()
    for name in order:
        mine=P('vendor/grants')/(name+'.lsrk')
        published=P(__file__).resolve().parents[3]/'grants'/(name+'.lsrk')
        if published.exists():
            assert mine.read_bytes()==published.read_bytes(),f'vendor/grants/{name}.lsrk differs from the grants port'
    body=''.join((P('vendor/grants')/(n+'.lsrk')).read_text() for n in order)
    names=sorted(set(re.findall(r'\bbase_[a-z_0-9]+',body)))
    (tmp/'web_modules_grants.lsrk').write_text('from "text.lsrk" import '+', '.join(names)+'\n'+body)
