from pathlib import Path as P
import shutil

def stage(tmp, group=P.cwd()):
    for file in P('vendor/contract').glob('*.lsrk'):
        shutil.copy(file,tmp/file.name)
    shutil.copy(group.parent/"sanitize/sanitize.lsrk",tmp)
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
