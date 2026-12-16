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

GRANTS_ORDER=['types','sha256','text','local','vocabulary','codec','ucd','unicode','origin']

def grants_join(folder):
    """The grants sources in the grants crate's order, behind one base import."""
    import re
    body=''.join((P(folder)/(n+'.lsrk')).read_text() for n in GRANTS_ORDER)
    names=sorted(set(re.findall(r'\bbase_[a-z_0-9]+',body)))
    return 'from "text.lsrk" import '+', '.join(names)+'\n'+body

def grants_text():
    mine=P('vendor/grants/web_modules_grants.lsrk')
    if mine.exists(): return mine.read_text()
    return grants_join('vendor/grants')

def grants(tmp):
    """Stage the vendored grants module. It must equal the published grants port."""
    text=grants_text()
    published=P(__file__).resolve().parents[3]/'grants'
    if (published/'origin.lsrk').exists():
        assert text==grants_join(published),'vendor/grants/web_modules_grants.lsrk differs from examples/exact3/grants'
    (tmp/'web_modules_grants.lsrk').write_text(text)
