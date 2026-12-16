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
        main=text.split('// Width')[-1].split('// The host')[-1]
        assert code.count(main)==1,name
        (root/path.name).write_text(text)
        (root/'source.inc').write_text(code.replace(main,'INSERT_HERE'))
        (root/'test.py').write_text(f'''from pathlib import Path
import subprocess,os
body=Path("{path.name}").read_text().split("// Width")[-1].split("// The host")[-1]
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

if __name__=='__main__':sweep(sys.argv[1:] or sorted(p.stem for p in Path('src').glob('*.lsrk')))
