"""Select whole declarations from pinned dependencies. Keep their original bodies."""
from pathlib import Path
import re

def dependencies(body, extra=()):
    return declarations(body,sorted(Path('vendor').rglob('*.lsrk')) + sorted(extra))

def declarations(body,files):
    decls={}
    for path in files:
        source=path.read_text()
        for match in re.finditer(r'(?m)^(?:pub )?(?:record|const|fn) (\w+).*\n(?:[ \t].*\n|\n)*',source+'\n'):
            name=match[1]
            assert name not in decls, name
            decls[name]=match[0].rstrip()+'\n'
    keep=set()
    def collect(source):
        for key in re.findall(r'\b\w+\b',source):
            if key in decls and key not in keep:
                keep.add(key)
                collect(decls[key])
    collect(body)
    return '\n'.join(decls[k] for k in decls if k in keep)

def join():
    shared = Path('../shared.lsrk').read_text()
    body = '\n'.join(p.read_text() for p in (Path(n+'.lsrk') for n in Path('order').read_text().split()))
    source = shared+'\n'+dependencies(body)+'\n'+body
    return re.sub(r'(?m)^ +', lambda m: '\t'*(len(m[0])//2), source)

if __name__=='__main__':
    print(join())
