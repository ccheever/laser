"""Alternate the order of each timing pair and check the output digests."""
import os, subprocess
from pathlib import Path
w = Path(os.environ["W"])
print("pair,first,rust_ns,k_ns,rust_maxrss_kib,k_maxrss_kib,events,checksum")
for i in range(5):
    order = ["rust","k"][::1 if i%2==0 else -1]
    pair = {}
    for mode in order:
        proc = subprocess.run(["/usr/bin/time","-f","%M",w/"bench",mode],capture_output=True,text=True,check=True)
        ns, count, digest = proc.stdout.split()
        pair[mode] = [ns,proc.stderr.strip(),count,digest]
    rust, k = pair["rust"],pair["k"]
    assert rust[2:] == k[2:]
    print(i+1,order[0],rust[0],k[0],rust[1],k[1],count,digest,sep=",")
