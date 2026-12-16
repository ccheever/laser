from pathlib import Path
import re,shutil

def stage(folder):
    for file in Path('vendor/base').glob('*.lsrk'):
        shutil.copy(file,folder)
    shutil.copy('../types.lsrk',folder)
    shutil.copy('../shared/unit_catalog.lsrk',folder)
    base=[Path('../vendor/base',x+'.lsrk') for x in ('fields','number','text')]
    base+=[Path('../vendor/toml',x+'.lsrk') for x in ('reader','position','diagnostic','render','projection','map')]
    (folder/'base.lsrk').write_text('\n'.join(l for p in base for l in p.read_text().splitlines() if not l.startswith('from '))+'\n')
    imports={}
    body=[]
    for path in Path('order').read_text().splitlines():
        for l in Path(path).read_text().splitlines():
            match=re.fullmatch(r'from "(.+)" import (.+)',l)
            if not match:
                body.append(l)
                continue
            name,symbols=match.groups()
            if name in {p.name for p in base}: name='base.lsrk'
            imports.setdefault(name,[]).extend(symbols.split(', '))
    headers=[f'from "{m}" import '+', '.join(names) for m,names in imports.items()]
    source='\n'.join(headers+body)+'\n'
    (folder/'defects.lsrk').write_text(source)
    return source
