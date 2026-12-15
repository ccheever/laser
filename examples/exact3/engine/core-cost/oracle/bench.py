import os, subprocess, resource, sys
from pathlib import Path
w=Path(os.environ["CC_WORK"])
print("grid", len(Path("oracle/grid.tsv").read_text().splitlines()) * 10000, "calls, ns and max RSS (KiB)")
for i in range(10):
    pair={}
    for name in (["rust","k"] if i%2==0 else ["k","rust"]):
        p=subprocess.Popen([w/"bench",name],stdout=subprocess.PIPE)
        _,status,usage=os.wait4(p.pid,0)
        p.returncode=os.waitstatus_to_exitcode(status)
        assert not status
        t,n=map(int,p.stdout.read().split())
        pair[name]=(t,usage.ru_maxrss//(1024 if sys.platform=="darwin" else 1),n)
    assert pair["rust"][2]==pair["k"][2]
    print(i,"rust",*pair["rust"][:2],"k",*pair["k"][:2],"checksum",n)
