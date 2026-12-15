import os, subprocess, sys
print("exact_track_fraction,1817856 calls per process")
print("first,rust_ns,k_ns,rust_peak_kib,k_peak_kib,checksum")
for i in range(10):
    samples={}
    for arm in (['rust','k'] if i%2==0 else ['k','rust']):
        proc=subprocess.Popen(['./bench',arm],stdout=subprocess.PIPE,text=True)
        _,status,usage=os.wait4(proc.pid,0)
        proc.returncode=status
        assert status==0
        elapsed,checksum=proc.stdout.read().split()
        peak = usage.ru_maxrss // 1024 if sys.platform == "darwin" else usage.ru_maxrss
        samples[arm]=(elapsed,peak,checksum)
    r,k=samples['rust'],samples['k']
    assert r[2]==k[2]
    print(next(iter(samples)),r[0],k[0],r[1],k[1],r[2],sep=',')
