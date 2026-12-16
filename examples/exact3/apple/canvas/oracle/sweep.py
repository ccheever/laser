from pathlib import Path
import csv, os, shutil, subprocess, sys, json
from run import stage, tests, work, here
from owners import driver, owner_source
import hashlib, inspect, re

def sweep(names):
    root=work/'seeds'
    if root.exists():shutil.rmtree(root)
    root.mkdir()
    rows=list(map(json.loads,Path('oracle/stock.jsonl').read_text().splitlines()))
    code=stage()
    for f in work.glob('*.lsrk'):
        if f.name in ('types.lsrk','frames.lsrk','retirements.lsrk','hooks.lsrk','labels.lsrk','sessions.lsrk','revisions.lsrk','wakes.lsrk'):
            shutil.copy(f,root)
    shutil.copy('../oracle/wasm.js',root)
    Path(root/'tests.inc').write_text(tests(rows))
    for name in names:
        path=Path('src')/(name+'.lsrk')
        text=path.read_text()
        prefix={'min_content':'// Width','session':'// The host'}.get(name)
        start=text.index(prefix)+len(prefix) if prefix else 0
        main=text[start:]
        assert all(line.startswith(('from ', '//')) or not line.strip() for line in text[:start].splitlines())
        assert code.count(main)==1,name
        (root/path.name).write_text(text)
        (root/'source.inc').write_text(code.replace(main,'INSERT_HERE'))
        (root/'test.py').write_text(f'''from pathlib import Path
import subprocess,os
body=Path("{path.name}").read_text()[{start}:]
Path("test.lsrk").write_text(Path("source.inc").read_text().replace("INSERT_HERE",body)+"\\n"+Path("tests.inc").read_text())
subprocess.run([os.environ["LASER"],"build","test.lsrk","--target=wasm32","--release","--lean","-o","test.wasm"],check=True)
subprocess.run(["node","wasm.js","test.wasm"],check=True)
''')
        dst=here/'oracle'/(name+'.tsv')
        dst.unlink(missing_ok=True)
        args=['kmutate',path.name,'--root','.','--run','python3 -B test.py','--jobs','1','--seed','1','--max','16','--timeout','120','--out',str(dst)]
        check=subprocess.run(args,cwd=root)
        assert check.returncode in (0,1) and dst.exists()
        survivors=[r for r in csv.DictReader(dst.open(),delimiter='\t') if r['result']!='refused']
        print(name,survivors,flush=True)

def worker():
    root=work/'worker_seeds'
    if root.exists():shutil.rmtree(root)
    root.mkdir()
    shutil.copy('../types.lsrk',root)
    shutil.copy('owner/worker.lsrk',root)
    (root/'worker.rs').write_text(driver())
    (root/'shared.inc').write_text(owner_source('worker').split('// Keep the recorder')[0])
    (root/'test.py').write_text('''from pathlib import Path
import subprocess,os
Path("worker.lsrk").write_text(Path("shared.inc").read_text()+Path("worker.lsrk").read_text())
subprocess.run([os.environ["LASER"],"build","worker.lsrk","--owner","AppleCanvasWorker","--release","--lean","--emit-abi","workerabi","--static-lib","libapple_canvas_worker.a"],check=True)
subprocess.run(["rustc","--edition=2021","--cfg","exact_canvas_measure","-O","worker.rs","-Lnative=.","-lstatic=apple_canvas_worker","-o","driver"],check=True)
subprocess.run(["./driver"],check=True)
''')
    dst=here/'oracle/worker.tsv'
    dst.unlink(missing_ok=True)
    args=['kmutate','worker.lsrk','--root','.','--run','python3 -B test.py','--jobs','1','--seed','1','--max','16','--timeout','120','--out',str(dst)]
    check=subprocess.run(args,cwd=root)
    assert check.returncode in (0,1) and dst.exists()

def results():
    allowed=list(csv.DictReader(Path('mutation-survivors.tsv').open(),delimiter='\t'))
    totals={}
    for name in ['replay','commands','min_content','session','roster','publication','worker']:
        table=Path('oracle')/('mutations.tsv' if name=='replay' else name+'.tsv')
        rows=list(csv.DictReader(table.open(),delimiter='\t'))
        file=Path('replay.lsrk') if name=='replay' else Path('owner' if name=='worker' else 'src')/(name+'.lsrk')
        source=file.read_text().splitlines()
        assert rows and all(source[int(r['line'])-1].strip()==r['source'].strip() for r in rows),file
        for r in rows:
            if r['result']=='refused':continue
            assert r['result']=='SURVIVED' and any(a['reason'] and all(a[k]==r[k] for k in ('file','line','was','became')) for a in allowed),r
        totals[name]=dict(seeded=len(rows),refused=sum(r['result']=='refused' for r in rows))
    return totals

manifest=Path('oracle/mutation-inputs.json')
names=['replay','commands','min_content','session','roster','publication','worker']

def pins():
    version=subprocess.check_output([os.environ['LASER'],'--version'],text=True)
    pin=re.search('git=([0-9a-f]+)',version)[1]
    assert pin==os.environ['K_PIN']
    return pin

def inputs():
    # Hash what gets compiled, including the rendered test programs.
    # Avoid coupling worker-only edits to independent Wasm sweeps.
    pin=pins()
    rows=list(map(json.loads,Path('oracle/stock.jsonl').read_text().splitlines()))
    def digest(b):return hashlib.sha256(b).hexdigest()
    def sources(files):return {str(f):digest(Path(f).read_bytes()) for f in files}
    def rendered(**kw):return {k:digest(v.encode()) for k,v in kw.items()}
    def group(**kw):return {'compiler':pin,**kw}
    # group.py mutate reads provider declarations, never the Cargo installer.
    replay=group(**rendered(unit=Path('oracle/unit.py').read_text().split('def install(')[0]),
                 **sources(['replay.lsrk','oracle/vectors.txt','../oracle/group.py',
                            '../oracle/wasm.js','vendor/canvas/codes.lsrk']))
    common=group(**sources(['replay.lsrk','../types.lsrk','oracle/cases.py','oracle/assemble.py',
                  'oracle/stock.jsonl','oracle/roster.jsonl','../oracle/wasm.js',
                  *sorted(Path('src').glob('*.lsrk')),*sorted(Path('vendor').rglob('*.lsrk')),
                  *sorted(Path('oracle').glob('*.lsrk')),
                  *['../shared/'+f+'.lsrk' for f in ['hooks','labels','frames','wakes','sessions','revisions']]]),
                 **rendered(unit=stage(),tests=tests(rows),script=inspect.getsource(sweep)))
    native=group(**sources(['../types.lsrk','owner/worker.lsrk','oracle/worker.rs',
                   'oracle/adapter/pump.rs','oracle/adapter/charge.rs','oracle/adapter/message.rs',
                   'vendor/num/writer.lsrk','oracle/pump.rs',
                   *['../shared/'+f+'.lsrk' for f in ['hooks','frames','retirements','sessions','revisions']]]),
                 **rendered(unit=owner_source('worker'),tests=driver(),script=inspect.getsource(worker)))
    return {'replay':replay,'portable':common,'worker':native}

def record(name,hashes):
    group=name if name in ('worker','replay') else 'portable'
    table=Path('oracle')/('mutations.tsv' if name=='replay' else name+'.tsv')
    return dict(group=group,sha256=hashlib.sha256(json.dumps(hashes[group],sort_keys=True).encode()).hexdigest(),
                table=hashlib.sha256(table.read_bytes()).hexdigest() if table.exists() else None)

def verify():
    data=json.loads(manifest.read_text())
    hashes=inputs()
    for name in names:
        assert record(name,hashes)==data['results'][name],name+' mutation inputs changed, run ./check.sh mutate'
    assert hashes==data['inputs']
    return results()

if __name__=='__main__':
    old=json.loads(manifest.read_text())['results'] if manifest.exists() else {}
    hashes=inputs()
    dirty=[n for n in names if old.get(n)!=record(n,hashes)]
    if 'replay' in dirty:subprocess.run([sys.executable,'-B','../oracle/group.py','mutate'],check=True)
    portable=[n for n in dirty if n not in ('worker','replay')]
    if portable:sweep(portable)
    if 'worker' in dirty:worker()
    print('Swept',dirty,flush=True)
    print(results())
    manifest.write_text(json.dumps(dict(inputs=hashes,results={n:record(n,hashes) for n in names}),indent=2,sort_keys=True)+'\n')
    print(verify())
