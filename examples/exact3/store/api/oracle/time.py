"""Paired end-to-end replay times and process peak RSS on macOS."""
import re, statistics, subprocess, sys
id=sys.argv[1]
def one(arm):
    p=subprocess.run(['/usr/bin/time','-l','./'+id+'-release',arm],capture_output=True,text=True,check=True)
    ns,digest,count=map(int,p.stdout.split())
    rss=int(re.search(r'(\d+)\s+maximum resident set size',p.stderr)[1])
    return ns/1e6,rss,digest,count
assert one('k')[2:]==one('rust')[2:]
print('Pair | Rust ms | K ms | Rust peak B | K peak B')
print('---|---:|---:|---:|---:')
changes=[]
for i in range(9):
    order=['rust','k'] if i%2==0 else ['k','rust']
    pair={a:one(a) for a in order}
    r,k=pair['rust'],pair['k']
    assert r[2:]==k[2:]
    changes.append(k[0]/r[0])
    print(f'{i+1} | {r[0]:.4f} | {k[0]:.4f} | {r[1]} | {k[1]}')
print(f'\n{r[3]} frames per replay. K/Rust median {statistics.median(changes):.3f}, range {min(changes):.3f} to {max(changes):.3f}.')
