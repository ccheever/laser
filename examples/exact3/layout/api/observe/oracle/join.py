"""Load the lead's source manifest, stopping before the job and transaction consumers."""
import csv,sys
from work import *
sys.path.insert(0,str(API/'oracle'))
import groups
src=list(groups.SOURCES)
with open('GROUPS.tsv') as f:
    order=[row['group'] for row in csv.DictReader(f,delimiter='\t')]
assert all(order.index(g)<order.index('observe') for g in ['core','tree','graph','scene'])
for name in order:
    if name!='core':src.extend(groups.production(name))
    if name=='observe':break
groups.names(src)
path=OUT/'join.lsrk'
path.write_text('\n'.join(groups.read_source(f) for f in src)+ '\n'+(ROOT/'oracle/join.lsrk').read_text())
result=json.loads(run(LASER,'test',path,'--json'))
assert result['ok'] and result['passed']>=1 and len(result['arms'])==3
snapshots=Path(os.environ.get('BASE_SNAPSHOTS',API.parents[1]/'base/snapshot'))
if snapshots.is_dir():
    current=max(p for p in snapshots.iterdir() if p.is_dir() and p.name.isdecimal())
    table=Path('vendor/base/table.lsrk')
    assert table.read_bytes()==(current/table.name).read_bytes()
    result['base_table_snapshot']=current.name
print(json.dumps(result))
