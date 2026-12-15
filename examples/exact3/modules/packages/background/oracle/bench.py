import json, subprocess
from pathlib import Path

def bench(pkg, target, work):
    (pkg/'examples/bg_bench.rs').write_text('#[allow(dead_code)]\n#[path="'+str(work/'abi/background.rs')+'"] mod bg;\n'+Path('oracle/bench.rs').read_text())
    subprocess.run(['cargo','rustc','--offline','--locked','--release','--example','bg_bench','--','-Lnative='+str(work),'-lstatic=bg'],cwd=pkg,check=True)
    def sample(arm):
        p = subprocess.run(['/usr/bin/time','-f','%M',target/'release/examples/bg_bench',arm],check=True,text=True,capture_output=True)
        ns,n = map(int,p.stdout.split())
        return [ns,int(p.stderr),n]
    sample('k')
    sample('rust')
    pairs=[{a:sample(a) for a in (['k','rust'] if i%2 else ['rust','k'])} for i in range(7)]
    assert len({s[2] for p in pairs for s in p.values()})==1
    report = dict(workload='validate registration 5 x 100000',units=['ns','peak process KiB','message bytes'],pairs=pairs)
    print(json.dumps(report))
    Path('oracle/baseline.json').write_text(json.dumps(report,indent=2)+'\n')
