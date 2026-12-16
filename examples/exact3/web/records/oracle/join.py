"""Resolve a private join in scratch, copying only reachable vendor declarations."""
from pathlib import Path
import re, os, hashlib

def modules():
    folder=Path(os.environ.get("WEB_RECORDS_SHARED","../shared"))
    return {name:folder/name for name in ('plan_view.lsrk','file_map.lsrk')}

def dependencies():
    return {name:hashlib.sha256(path.read_bytes()).hexdigest() for name,path in modules().items()}

def stage(unit,source):
    # Laser resolves imports only among sibling files in the build tree.
    for name,publisher in modules().items():
        if f'from "{name}" import ' in source:
            (unit.parent/name).write_bytes(publisher.read_bytes())
    unit.write_text(source)

def build_hashes(folder):
    # lsri_hash in the ABI header can survive changes to function bodies.
    # Hash each emitted C translation unit too, omitting only the command
    # comment, whose absolute input path varies across checkouts.
    headers={}
    bodies={}
    for name in ['records.lsrk',*modules()]:
        header=(folder/Path(name).with_suffix('.h')).read_text()
        headers[name]=re.search(r'lsri_hash=([0-9a-f]{64})',header)[1]
        source=(folder/Path(name).with_suffix('.c')).read_bytes()
        code,n=re.subn(rb'^\* command: laser build [^\n]*\n',b'',source,count=1,flags=re.M)
        assert n==1,name
        bodies[name]=hashlib.sha256(code).hexdigest()
    return dict(header_lsri=headers,generated_c_sha256=bodies,
                archive_sha256=hashlib.sha256((folder.parent/'librecords.a').read_bytes()).hexdigest())


def join(files, integrated=False):
    shared = Path('../types.lsrk')
    if not shared.exists():
        shared = Path('types.lsrk')
    owner = '\n'.join(Path(f).read_text() for f in files)
    imports=re.findall(r'^from .*$',owner,re.M)
    owner=re.sub(r'^from .*$', '',owner,flags=re.M)
    definitions = {}
    digest = set()
    pattern = r'^(?:pub )?(?:fn|const|record|sum) +(\w+)'
    for path in sorted(Path('vendor').rglob('*.lsrk')):
        s = re.sub(r'^(?:@export_abi|from .*?)\n', '', path.read_text(), flags=re.M)
        s = re.sub('^ +', lambda m: chr(9)*(len(m[0])//2), s, flags=re.M)
        starts = list(re.finditer(pattern,s,re.M))
        for i,m in enumerate(starts):
            name = m[1]
            assert name not in definitions, name
            end = starts[i+1].start() if i+1<len(starts) else len(s)
            if path==Path("vendor/base/digest.lsrk"): digest.add(name)
            definitions[name] = s[m.start():end]
    def references(s):
        return set(re.findall(r'\b\w+\b',s)) & definitions.keys()
    pending = references(owner)
    used = set()
    while pending:
        n = pending.pop()
        used.add(n)
        pending |= references(definitions[n])-used
    if integrated:
        base=[Path('vendor/base')/(name+'.lsrk') for name in ('fields','text','radix','number','pull','json')]
        # The lead's oracle/owners.py supplies the used private vendor
        # declarations. Listing those a second time duplicates dg_boundary.
        deps=['from "types.lsrk" import WebSpan, WebRequest, WebCompletion']
        deps.extend(body.rstrip() for k,body in definitions.items() if k in used and k in digest)
        listing=base+[Path('linked/private.lsrk')]+list(files)
        return {'linked/private.lsrk':'\n'.join(deps)+'\n','order':'\n'.join(map(str,listing))+'\n'}
    return '\n'.join(imports+[s for n,s in definitions.items() if n in used]+[shared.read_text(),owner])+'\n'

def integrated(write=False):
    for name,value in join(sorted(Path('.').glob('*.lsrk')),True).items():
        if write:
            Path(name).parent.mkdir(exist_ok=True)
            Path(name).write_text(value)
        assert Path(name).read_text()==value,name

if __name__=="__main__":
    integrated(write=True)
