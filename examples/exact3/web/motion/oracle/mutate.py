from pathlib import Path
import subprocess,os,csv
from join import source

def mutants(work,laser,stock,which=None):
    original=source()
    table=list(csv.reader(open("oracle/behavior.tsv"),delimiter='\t'))
    refused=[]
    for i,(path,label,before,after) in enumerate(table):
        if which is not None and i not in which: continue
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
        if failed: refused.append(label)
    return refused

if __name__=="__main__":
    import sys
    work=Path(os.environ['TMPDIR'])
    stock=Path(os.environ['CARGO_TARGET_DIR'])/'wasm32-unknown-unknown/release/exact_web_motion.wasm'
    print(mutants(work,os.environ['LASER'],stock,range(int(sys.argv[1]),int(sys.argv[2]))))
