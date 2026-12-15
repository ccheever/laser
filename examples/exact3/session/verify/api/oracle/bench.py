import os,subprocess,statistics
from pathlib import Path
exe=Path(os.environ['CARGO_TARGET_DIR'])/'release/sv-oracle'
sample=Path('cases.jsonl').read_bytes().splitlines()[0]+b'\n'
def run(lang):
    return tuple(map(int,subprocess.check_output([exe,lang],input=sample).split()))
pairs=[]
for i in range(10):
    a,b=('rust','k') if i%2 else ('k','rust')
    result={a:run(a),b:run(b)}
    r,k=result['rust'],result['k']
    assert r[2]==k[2]
    if i:
        pairs.append(k[0]/r[0])
        print(a,*r[:2],*k[:2])
print('K/Rust median, min, max',*(round(x(pairs),3) for x in (statistics.median,min,max)))
