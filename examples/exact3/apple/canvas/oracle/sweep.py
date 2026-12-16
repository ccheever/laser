from pathlib import Path
import csv, os, shutil, subprocess, sys, json
from run import stage, tests, work, here
from owners import driver, owner_source
import hashlib, inspect, re

def replay_cases():
    import group, unit
    group.unit=vars(unit)
    code=group.source()
    body,_,_=group.cases(Path('oracle/vectors.txt').read_text(),code)
    return group.providers()+code,body

def focused(name,body):
    # Preserve private helpers, and select just this file's exported tests.
    # The scalar suite uses every other vector before its full replay.
    prefixes={'commands':('list_','space','invalid_status','supported','inverse_axis'),
              'min_content':('shape_','measure_','callback','next','finish_','final_soft'),
              'publication':('publish',),'session':('frame','worker_wake','inputs','names'),
              'roster':('roster_',)}
    out=[]
    for part in re.split(r'(?=^@export_abi|^fn )',body,flags=re.M):
        m=re.search(r'pub fn test_apple_canvas_(\w+)',part)
        if not m or (int(m[1])%2==0 if name=='replay' else m[1].startswith(prefixes[name])):
            out.append(part)
    result=''.join(out)
    assert 0<result.count('pub fn test_')<body.count('pub fn test_'),name
    return result

def sweep(names):
    import tempfile
    root=work/'seeds'
    if root.exists():shutil.rmtree(root)
    root.mkdir()
    rows=list(map(json.loads,Path('oracle/stock.jsonl').read_text().splitlines()))
    unit=stage()
    body=tests(rows)
    for name in names:
        with tempfile.TemporaryDirectory(dir=root) as folder:
            dest=Path(folder)
            shutil.copy('../oracle/wasm.js',dest)
            if name=='replay':
                path=Path('replay.lsrk')
                code,vectors=replay_cases()
            else:
                path=Path('src')/(name+'.lsrk')
                code,vectors=unit,body
                for f in ('types','frames','hooks','labels','sessions','revisions','wakes'):
                    shutil.copy(work/(f+'.lsrk'),dest)
            text=path.read_text()
            prefix={'min_content':'// Width','session':'// The host'}.get(name)
            start=text.index(prefix)+len(prefix) if prefix else 0
            main=text[start:]
            assert all(line.startswith(('from ', '//')) or not line.strip() for line in text[:start].splitlines())
            assert code.count(main)==1,name
            (dest/path.name).write_text(text)
            (dest/'source.inc').write_text(code.replace(main,'INSERT_HERE'))
            (dest/'fast.inc').write_text(focused(name,vectors))
            (dest/'full.inc').write_text(vectors)
            (dest/'test.py').write_text(f'''from pathlib import Path
import subprocess,os,sys
body=Path("{path.name}").read_text()[{start}:]
tests=Path(sys.argv[1]+".inc").read_text()
Path("test.lsrk").write_text(Path("source.inc").read_text().replace("INSERT_HERE",body)+"\\n"+tests)
subprocess.run([os.environ["LASER"],"build","test.lsrk","--target=wasm32","--release","--lean","-o","test.wasm"],check=True)
count=subprocess.check_output(["node","wasm.js","test.wasm"])
assert int(count)==tests.count("pub fn test_")
''')
            dst=here/'oracle'/('mutations.tsv' if name=='replay' else name+'.tsv')
            maximum=12 if name=='replay' else 16
            out=root/(name+'.tsv')
            args=['kmutate',path.name,'--root','.','--fast','python3 -B test.py fast',
                  '--run','python3 -B test.py full','--jobs','2','--seed','1','--max',str(maximum),
                  '--timeout','120','--out',str(out)]
            check=subprocess.run(args,cwd=dest)
            assert check.returncode in (0,1) and out.exists()
            entries=list(csv.DictReader(out.open(),delimiter='\t'))
            assert len(entries)==maximum
            shutil.copyfile(out,dst)
            print(name,[r for r in entries if r['result']!='refused'],flush=True)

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
    scalar,checks=replay_cases()
    script=inspect.getsource(focused)+inspect.getsource(sweep)
    replay=group(**rendered(script=inspect.getsource(replay_cases)+script,source=scalar,tests=checks,unit=Path('oracle/unit.py').read_text().split('def install(')[0]),
                 **sources(['replay.lsrk','oracle/vectors.txt','../oracle/group.py','../oracle/test_reports.py',
                            '../oracle/wasm.js','vendor/canvas/codes.lsrk']))
    common=group(**sources(['replay.lsrk','../types.lsrk','oracle/cases.py','oracle/assemble.py',
                  'oracle/stock.jsonl','oracle/roster.jsonl','../oracle/wasm.js',
                  *sorted(Path('src').glob('*.lsrk')),*sorted(Path('vendor').rglob('*.lsrk')),
                  *sorted(Path('oracle').glob('*.lsrk')),
                  *['../shared/'+f+'.lsrk' for f in ['hooks','labels','frames','wakes','sessions','revisions']]]),
                 **rendered(unit=stage(),tests=tests(rows),script=script))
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
    portable=[n for n in dirty if n!='worker']
    if portable:sweep(portable)
    if 'worker' in dirty:worker()
    print('Swept',dirty,flush=True)
    print(results())
    manifest.write_text(json.dumps(dict(inputs=hashes,results={n:record(n,hashes) for n in names}),indent=2,sort_keys=True)+'\n')
    print(verify())
