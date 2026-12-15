import os,subprocess,re
from pathlib import Path
d=Path(os.environ["LANE_ROOT"])/"scratch/u"
print("pair,first,rust_ns,k_ns,rust_rss_bytes,k_rss_bytes,checksum")
for i in range(5):
    times={}
    rss={}
    digest=set()
    order=["rust","k"][::1-2*(i%2)]
    for who in order:
        r=subprocess.run(["/usr/bin/time","-l",str(d/"bench"),who],capture_output=True,text=True,check=True)
        ns,check=r.stdout.strip().split()
        digest.add(check)
        times[who]=ns
        rss[who]=re.search(r"(\d+)\s+maximum resident set size",r.stderr)[1]
    assert len(digest)==1
    print(i+1,order[0],times["rust"],times["k"],rss["rust"],rss["k"],check,sep=",")
