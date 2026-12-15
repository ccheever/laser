"""Paired end-to-end replay times and process peak RSS on macOS and Linux."""
import os, tempfile, statistics, subprocess, sys
id=sys.argv[1]
def one(arm):
    with tempfile.TemporaryFile() as log:
        with subprocess.Popen(['./'+id+'-release',arm], stdout=log) as p:
            _, status, usage = os.wait4(p.pid, 0)
            p.returncode = os.waitstatus_to_exitcode(status)
            if p.returncode: raise RuntimeError((arm,p.returncode))
        log.seek(0)
        ns,digest,count=map(int,log.read().split())
    rss=usage.ru_maxrss * (1 if sys.platform=='darwin' else 1024)
    return ns/1e6,rss,digest,count
assert one('k')[2:]==one('rust')[2:]
print('Pair | Rust ms | K ms | Rust peak B | K peak B')
print('---|---:|---:|---:|---:')
changes=[]
for i in range(3):
    order=['rust','k'] if i%2==0 else ['k','rust']
    pair={a:one(a) for a in order}
    r,k=pair['rust'],pair['k']
    assert r[2:]==k[2:]
    changes.append(k[0]/r[0])
    print(f'{i+1} | {r[0]:.4f} | {k[0]:.4f} | {r[1]} | {k[1]}')
print(f'\n{r[3]} frames per replay. K/Rust median {statistics.median(changes):.3f}, range {min(changes):.3f} to {max(changes):.3f}.')
