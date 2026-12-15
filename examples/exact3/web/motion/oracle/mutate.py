"""Build each independent change from K. Require a real Rust mismatch."""
import csv
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import subprocess
from join import source

def mutants(work,laser,stock):
    original=source()
    table=list(csv.reader(open("oracle/behavior.tsv"),delimiter='\t'))
    def check(entry):
        i,(path,label,before,after)=entry
        chunk=Path(path).read_text()
        assert chunk.count(before)==1 and before!=after,(label,chunk.count(before))
        name='mutation'+str(i)
        src=work/(name+'.lsrk')
        src.write_text(original.replace(chunk,chunk.replace(before,after)))
        wasm=work/(name+'.wasm')
        cmd=[laser,"build",str(src),"--release","--lean","--target=wasm32","--wasm-shim","oracle/adapter/wasm.c","-o",str(wasm)]
        p=subprocess.run(cmd,capture_output=True,text=True)
        assert not p.returncode,(label,p.stdout[-800:],p.stderr[-800:])
        test=['node','oracle/wasm.mjs',str(stock),str(wasm)]
        p=subprocess.run(test,capture_output=True,text=True)
        (work/(name+'.log')).write_text(p.stderr)
        failed=p.returncode!=0 and 'AssertionError' in p.stderr
        print(i,label,'refused' if failed else 'SURVIVED',flush=True)
        return label,failed
    with ThreadPoolExecutor(max_workers=2) as pool:
        return dict(pool.map(check,enumerate(table)))
