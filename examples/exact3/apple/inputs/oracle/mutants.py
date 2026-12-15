"""Run per-module mutant checks against every replay reaching that module."""
import csv
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import re,tempfile
import schedule,arm,edge

def selection(name,work):
    # Compile the changed file, every test reaching it, and their dependencies.
    # Imports are staged from the same vendored sources as the library build.
    if name in ['fixture.lsrk','debug.lsrk','location.lsrk']:
        import fixture
        fixture.stage(work)
        tests=fixture.cases()
        source=(work/'fixture.lsrk').read_text()
    else:
        tests=arm.replay()+edge.replay()+Path('oracle/private.lsrk').read_text()+schedule.cases()
        source=''.join(Path(n).read_text()+'\n' for n in Path('order').read_text().splitlines())
    decl=re.compile(r'^(?:@export_abi\n)?(?:pub )?(?:fn|const|record) (\w+).*\n(?:\t.*\n)*',re.M)
    items={m[1]:m[0] for m in decl.finditer(source)}
    dirty=set(decl.findall(Path(name).read_text()))
    assert dirty and dirty<=items.keys(),name
    def uses(text):
        return set(re.findall(r'\b\w+',text)) & items.keys()
    deps={key:uses(text) for key,text in items.items()}
    while True:
        more={key for key,refs in deps.items() if dirty & refs}
        if more<=dirty: break
        dirty.update(more)
    cases=[t for t in re.split(r'(?m)(?=^pub fn test_)',tests) if dirty & uses(t)]
    assert cases,name
    needed=uses(''.join(cases)) | set(decl.findall(Path(name).read_text()))
    while True:
        more=set().union(*(deps[key] for key in needed))
        if more<=needed: break
        needed.update(more)
    body=''.join(v for key,v in items.items() if key in needed)
    words=set(re.findall(r'\b\w+',body))
    imports=[]
    for line in source.splitlines():
        if not line.startswith('from '): continue
        module,names=line.split(' import ')
        used=[x for x in names.split(', ') if x in words]
        if used: imports.append(module+' import '+', '.join(used))
    return '\n'.join(imports)+'\n'+body+''.join(cases),len(cases)

def replay(name,root,laser,run):
    with tempfile.TemporaryDirectory(dir=root) as d:
        path=Path(d)/'fault.lsrk'
        source,n=selection(name,Path(d))
        path.write_text(source)
        module=path.with_suffix('.wasm')
        run(laser,'build',path,'--lean','--dev','--target=wasm32','-o',module)
        count=int(run('node','oracle/wasm.js',module).split()[0])
        assert count==n

def assess(path,name):
    rows=list(csv.DictReader(path.open(),delimiter='\t'))
    assert rows
    lines=Path(name).read_text().splitlines()
    fields=('file','line','was','became','source')
    def key(row):
        return tuple(row[k].strip() for k in fields)
    known={}
    with Path('mutation-survivors.tsv').open() as f:
        for item in csv.DictReader(f,delimiter='\t'):
            if item['file']!=name: continue
            assert item['reason'].strip() and key(item) not in known
            known[key(item)]=item['reason']
    equivalents=[]
    for row in rows:
        assert row['file']==name and lines[int(row['line'])-1].strip()==row['source'].strip(),row
        if row['result']=='refused': continue
        assert row['result']=='SURVIVED' and key(row) in known,row
        equivalents.append(dict(line=int(row['line']),was=row['was'],became=row['became']))
    assert not set(known)-{key(r) for r in rows if r['result']=='SURVIVED'},name
    return dict(tried=len(rows),refused=len(rows)-len(equivalents),equivalent=len(equivalents),
                sites=equivalents)

def seeds(root,run):
    names=[n for n in Path('order').read_text().splitlines() if not n.startswith('vendor/')]
    names+=['fixture.lsrk','debug.lsrk','location.lsrk']
    def sample(name):
        path=root/(name+'.tsv')
        print(run('kmutate',name,'--root','.','--run','./check.sh mutant '+name,
                  '--seed','1','--out',path,allow_survivors=True),flush=True)
        return name,path
    # Each job mutates an independent copy. The Cargo phase runs afterwards.
    with ThreadPoolExecutor(max_workers=3) as pool:
        results=list(pool.map(sample,names))
    return {name:assess(path,name) for name,path in results}
