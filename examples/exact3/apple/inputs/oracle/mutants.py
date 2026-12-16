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

def implementations():
    names=[n for n in Path('order').read_text().splitlines() if not n.startswith('vendor/')]
    names+=['fixture.lsrk','debug.lsrk','location.lsrk']
    assert set(names)=={p.name for p in Path('.').glob('*.lsrk')}
    import owned
    return names+owned.members()

def fingerprint(root,name):
    # Compiler, replay driver, all vendored inputs and the exact reduced
    # test program must match before accepting a recorded fault report.
    import hashlib,os
    h=hashlib.sha256()
    def add(data):
        h.update(len(data).to_bytes(8,'big'))
        h.update(data)
    add(os.environ['K_PIN'].encode())
    add(name.encode())
    add(Path(name).read_bytes())
    for path in sorted(Path('vendor').rglob('*')):
        if path.is_file() and path.suffix in ('.lsrk','.py','.rs','.h'):
            add(path.as_posix().encode())
            add(path.read_bytes())
    drivers=['seed.py','mutants.py','wasm.js','owned.py']
    if not name.startswith('state/'):
        drivers+=['arm.py','edge.py','worker.py','schedule.py','fixture.py','audit.py']
    for script in drivers:
        add(script.encode())
        add((Path('oracle')/script).read_bytes())
    with tempfile.TemporaryDirectory(dir=root) as d:
        work=Path(d)
        if name.startswith('state/'):
            import owned
            key=owned.graph(name)
            program=owned.stage(work,only=key)
            add(Path('oracle/'+owned.graphs[key][2]+'.js').read_bytes())
        else:
            program,_=selection(name,work)
        add(program.encode())
        for f in sorted(work.glob('*.lsrk')):
            # The stage's combined entry is reduced to program above.
            if f.name!='fixture.lsrk':
                add(f.name.encode())
                add(f.read_bytes())
    return h.hexdigest()

def seeds(root,run):
    import json,os
    pin=os.environ['K_PIN']
    assert 'git='+pin in run(os.environ['LASER'],'--version')
    published=Path('oracle/mutations.json')
    saved=json.loads(published.read_text()) if published.exists() else {}
    def sample(name):
        path=root/(name+'.tsv')
        path.parent.mkdir(exist_ok=True)
        digest=fingerprint(root,name)
        record=saved.get(name,{})
        checkpoint=root/'sweeps'/(digest+'.json')
        if record.get('sha256')!=digest and checkpoint.exists():
            record=json.loads(checkpoint.read_text())
        reused=record.get('sha256')==digest and record.get('compiler')==pin
        if reused:
            print('Rechecking recorded kmutate output',name,record['compiler'],flush=True)
            path.write_text(record['report'])
        else:
            report=run('kmutate',name,'--root','.', '--max','40','--jobs','1',
                       '--fast','python3 -B oracle/seed.py fast '+name,
                       '--run','python3 -B oracle/seed.py full '+name,
                       '--seed','1','--out',path,allow_survivors=True)
            print(report,flush=True)
            assert '0 timed out' in report and 'fast command refused' in report
            record=dict(sha256=digest,compiler=pin,report=path.read_text(),
                        fast_refused=int(re.search(r'fast command refused (\d+)',report)[1]))
            checkpoint.parent.mkdir(exist_ok=True)
            checkpoint.write_text(json.dumps(record))
        return name,record,reused
    # Each job mutates an independent copy. The Cargo phase runs afterwards.
    with ThreadPoolExecutor(max_workers=2) as pool:
        results=list(pool.map(sample,implementations()))
    summary={}
    for name,record,reused in results:
        counts=assess(root/(name+'.tsv'),name)
        summary[name]=dict(counts,compiler=record['compiler'],sha256=record['sha256'],recorded=reused,fast_refused=record["fast_refused"])
    records={name:record for name,record,_ in results}
    (root/'mutations.json').write_text(json.dumps(records,indent=2)+'\n')
    return summary
