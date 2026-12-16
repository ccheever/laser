"""Bind each sweep to its actual test source, replay data and compiler."""
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

group = Path.cwd()
root = group.parent
sys.path.insert(0, str(root/'oracle'))
from group import source

files = (group/'sources.order').read_text().split()
oracle = group/'oracle'
driver = root/'oracle/group.py'
node = root/'oracle/schedule/wasm.js'
prefix = source(group).split((group/files[0]).read_text())[0]
key = hashlib.sha256()
for data in [(os.getenv('K_PIN') or os.environ['LASER_PIN']).encode(),prefix.encode(),driver.read_bytes(),node.read_bytes(),
             Path(__file__).read_bytes(),(group/'mutation-survivors.tsv').read_bytes(),(group/'sources.order').read_bytes(),
             *(Path(name).read_bytes() for name in files),
             *((oracle/name).read_bytes() for name in ['vectors.txt','replay.lsrk','original.py','reference.rs','queue.rs'])]:
    key.update(hashlib.sha256(data).digest())
table = oracle/'kmutate.tsv'
record = oracle/'sweep.json'
if len(sys.argv)==1:
    receipt=json.loads(record.read_text())
    assert receipt['inputs']==key.hexdigest(), 'Repeat ./check.sh sweep after input changes'
    assert receipt['table']==hashlib.sha256(table.read_bytes()).hexdigest()
    with table.open() as f:
        all_rows=list(csv.DictReader(f,delimiter='\t'))
    assert all(r['reason'] not in ('','-') for r in all_rows if r['result']=='SURVIVED')
    assert set(r['file'] for r in all_rows)=={'arrival/'+name for name in files}
    print('Validated sweep',receipt)
    sys.exit()

work = Path(tempfile.mkdtemp(prefix='sweep.',dir=os.environ['CARGO_TARGET_DIR']))
print('Mutation logs in',work,flush=True)
src=work/'inputs'
src.mkdir()
trial=Path(sys.argv[1])
assert (trial/'unit.lsrk').read_text()==source(group)
tests=(trial/'tests.lsrk').read_text()
assert tests.startswith(source(group))
(src/'suffix').write_text(tests[len(source(group)):])
(src/'prefix').write_text(prefix)
shutil.copy(node,src/'wasm.js')
for name in files:
    shutil.copy(name,src/name)
(src/'probe.sh').write_text('''if [ -n "${LANE_ROOT:-}" ]; then source "$LANE_ROOT/lane-env.sh"; fi
set -eu
{ cat prefix; for part in '''+' '.join(files)+'''; do sed '/^from /d' "$part"; echo; done; cat suffix; } > probe.lsrk
"$LASER" build probe.lsrk --release --lean --target=wasm32 -o tests.wasm
node wasm.js
''')
rows=[]
for name in files:
    dest=work/(name+'.tsv')
    p=subprocess.run(['kmutate',src/name,'--root',src,'--jobs','2','--max','40','--timeout','15',
                      '--out',dest,'--run','bash probe.sh'],cwd=work)
    if not dest.exists():
        raise SystemExit(p.returncode or 1)
    print(dest.read_text()[:250],flush=True)
    with dest.open() as f:
        for item in csv.DictReader(f,delimiter='\t'):
            assert item['result'] in ('refused','SURVIVED'), item
            item['file']='arrival/'+item['file']
            rows.append(item)
print('Inputs',key.hexdigest())

columns=['file','line','was','became','result','reason']
with (group/'mutation-survivors.tsv').open() as f:
    known={tuple(r[c] for c in columns[:-1]):r['reason'] for r in csv.DictReader(f,delimiter='\t')}
for r in rows:
    r['reason']='-'
    if r['result']=='SURVIVED':
        k=tuple(r[c] for c in columns[:-1])
        assert k in known,k
        r['reason']=known.pop(k)
assert not known,known
with table.open('w') as f:
    out=csv.DictWriter(f,fieldnames=columns,extrasaction='ignore',lineterminator='\n',delimiter='\t')
    out.writeheader()
    out.writerows(rows)
receipt=dict(inputs=key.hexdigest(),table=hashlib.sha256(table.read_bytes()).hexdigest(),
             compiler=os.getenv('K_PIN') or os.environ['LASER_PIN'],command='./check.sh sweep',
             seeded=len(rows),refused=sum(r['result']=='refused' for r in rows))
record.write_text(json.dumps(receipt,indent=2)+'\n')
print(receipt)
