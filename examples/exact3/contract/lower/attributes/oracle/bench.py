import os, re, json, resource, sys
from pathlib import Path
def measure(run, work, here):
    original=(Path(os.environ['RUST_TREE'])/'contract/lower/src/tables.rs').read_text()
    rust=re.search(r'pub\(crate\) fn is_div\(.*?\n}',original,re.S).group()
    (work/'bench.rs').write_text(rust+'\n'+(here/'bench.rs').read_text())
    run('bench_build','rustc','--edition=2024','-O','bench.rs','--extern','cl_ffi=libcl_ffi.rlib','-L','.')
    raw=[]
    for i in range(6):
        pair={}
        for arm in (['rust','k'] if i%2==0 else ['k','rust']):
            r,w=os.pipe()
            pid=os.fork()
            if pid==0:
                os.dup2(w,1)
                os.execv(str(work/'bench'),['bench',arm])
            os.close(w)
            _,status,usage=os.wait4(pid,0)
            assert status==0
            count,ns=map(int,os.read(r,256).split())
            os.close(r)
            pair[arm]=dict(count=count,ns=ns,process_peak_kib=usage.ru_maxrss//(1024 if sys.platform=='darwin' else 1))
        print(pair,flush=True)
        raw.append(pair)
    (work/'baseline.json').write_text(json.dumps(raw,indent=2)+'\n')
