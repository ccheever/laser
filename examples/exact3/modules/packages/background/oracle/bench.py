import json, os, re, shutil, subprocess, sys
from pathlib import Path

def bench(pkg, target, work):
    shutil.copyfile(work/'abi/background.rs',pkg/'examples/doors/background.rs')
    (pkg/'examples/bg_bench.rs').write_text('#[allow(dead_code)]\n#[path="doors/background.rs"] mod bg;\n'+Path('oracle/bench.rs').read_text())
    subprocess.run(['cargo','rustc','--offline','--locked','--release','--example','bg_bench','--','-Lnative='+str(work),'-lstatic=bg'],cwd=pkg,check=True)
    def sample(arm):
        darwin=sys.platform=='darwin'
        flags=['-l'] if darwin else ['-f','%M']
        proc=subprocess.run([os.environ.get('TIME_BIN','time'),*flags,target/'release/examples/bg_bench',arm],
                            text=True,capture_output=True,check=True,env=dict(os.environ,LC_ALL='C'))
        ns,n=map(int,proc.stdout.split())
        if darwin:
            peak=re.search(r'(\d+)\s+maximum resident set size',proc.stderr)
            kib=int(peak[1])//1024
        else:
            kib=int(proc.stderr)
        return [ns,kib,n]
    sample('k')
    sample('rust')
    pairs=[{a:sample(a) for a in (['k','rust'] if i%2 else ['rust','k'])} for i in range(7)]
    assert len({s[2] for p in pairs for s in p.values()})==1
    report = dict(workload='validate registration 5 x 100000',units=['ns','peak process KiB','message bytes'],pairs=pairs)
    print(json.dumps(report))
    (work/'baseline.json').write_text(json.dumps(report,indent=2)+'\n')
