import json, os, subprocess, sys
from pathlib import Path

def bench(pkg, target, work):
    import shutil
    shutil.copyfile(work/'abi/background.rs',pkg/'examples/doors/background.rs')
    (pkg/'examples/bg_bench.rs').write_text('#[allow(dead_code)]\n#[path="doors/background.rs"] mod bg;\n'+Path('oracle/bench.rs').read_text())
    subprocess.run(['cargo','rustc','--offline','--locked','--release','--example','bg_bench','--','-Lnative='+str(work),'-lstatic=bg'],cwd=pkg,check=True)
    def sample(arm):
        with subprocess.Popen([target/'release/examples/bg_bench',arm],text=True,stdout=subprocess.PIPE) as p:
            output=p.stdout.read()
            _,status,usage=os.wait4(p.pid,0)
            p.returncode=os.waitstatus_to_exitcode(status)
            if p.returncode:
                raise subprocess.CalledProcessError(p.returncode,p.args)
        ns,n = map(int,output.split())
        kib=usage.ru_maxrss//1024 if sys.platform=='darwin' else usage.ru_maxrss
        return [ns,kib,n]
    sample('k')
    sample('rust')
    pairs=[{a:sample(a) for a in (['k','rust'] if i%2 else ['rust','k'])} for i in range(7)]
    assert len({s[2] for p in pairs for s in p.values()})==1
    report = dict(workload='validate registration 5 x 100000',units=['ns','peak process KiB','message bytes'],pairs=pairs)
    print(json.dumps(report))
    (work/'baseline.json').write_text(json.dumps(report,indent=2)+'\n')
