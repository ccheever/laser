"""Full, sorted, unique parser inputs captured by harvest.py."""
from pathlib import Path
import hashlib,subprocess
src=Path('harvest.bin').read_bytes().split(b'\0')
for exe in ('original','adapted'):
    with open('harvest.bin','rb') as inputs,open(exe+'.results','wb') as out:
        subprocess.run(['./'+exe],stdin=inputs,stdout=out,check=True,timeout=900)
original=Path('original.results').read_bytes().splitlines()
adapted=Path('adapted.results').read_bytes().splitlines()
assert len(original)==len(adapted)==len(src),(len(original),len(adapted),len(src))
n=0
for j,(s,a,b) in enumerate(zip(src,original,adapted)):
    if a==b:continue
    i=next((k for k,(x,y) in enumerate(zip(a,b)) if x!=y),min(len(a),len(b)))
    if n<20:print(j,s[:100],a[max(0,i-18):i+90],b[max(0,i-18):i+90])
    n+=1
assert n==0,n
print('Full corpus matched',len(src),'distinct parser sources')
with open('corpus.sha256','w') as f:
    for name in ['harvest.bin','original.results']:
        print(hashlib.sha256(Path(name).read_bytes()).hexdigest(),name,file=f)
