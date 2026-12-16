from pathlib import Path
import csv, os, shutil, subprocess, sys, json
from run import stage, tests, work, here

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
        args=['kmutate',path.name,'--root','.','--run','python3 -B test.py','--jobs','1','--seed','1','--max','16','--timeout','120','--out',str(dst)]
        check=subprocess.run(args,cwd=root)
        assert check.returncode in (0,1) and dst.exists()
        survivors=[r for r in csv.DictReader(dst.open(),delimiter='\t') if r['result']!='refused']
        print(name,survivors,flush=True)

def worker():
    from owners import owner_source
    root=work/'worker_seeds'
    root.mkdir(exist_ok=True)
    shutil.copy('../types.lsrk',root)
    shutil.copy('owner/worker.lsrk',root)
    shutil.copy('oracle/worker.rs',root)
    (root/'shared.inc').write_text(owner_source('worker').split('// Keep the recorder')[0])
    (root/'test.py').write_text('''from pathlib import Path
import subprocess,os
Path("worker.lsrk").write_text(Path("shared.inc").read_text()+Path("worker.lsrk").read_text())
subprocess.run([os.environ["LASER"],"build","worker.lsrk","--owner","AppleCanvasWorker","--release","--lean","--emit-abi","workerabi","--static-lib","libapple_canvas_worker.a"],check=True)
subprocess.run(["rustc","--edition=2021","-O","worker.rs","-Lnative=.","-lstatic=apple_canvas_worker","-o","driver"],check=True)
subprocess.run(["./driver"],check=True)
''')
    dst=here/'oracle/worker.tsv'
    args=['kmutate','worker.lsrk','--root','.','--run','python3 -B test.py','--jobs','1','--seed','1','--max','16','--timeout','120','--out',str(dst)]
    check=subprocess.run(args,cwd=root)
    assert check.returncode in (0,1) and dst.exists()

def verify():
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

if __name__=='__main__':
    if sys.argv[1:]:
        if sys.argv[1]=='worker':worker()
        else:sweep(sys.argv[1:])
    else:
        sweep(sorted(p.stem for p in Path('src').glob('*.lsrk')))
        worker()
        print(verify())
