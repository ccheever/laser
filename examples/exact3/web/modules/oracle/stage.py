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
