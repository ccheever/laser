from pathlib import Path
import csv,sys,json
root=Path(__file__).resolve().parents[1]
def read(p):
    with p.open() as f:return list(csv.DictReader(f,delimiter='\t'))
def key(r):return tuple(r[x] for x in ('file','line','was','became'))
allowed={key(r) for r in read(root/'mutation-survivors.tsv') if r['reason']}
survivors=set()
faults=[]
for name in (root/'sources.txt').read_text().splitlines():
    tests=read(Path('mutation')/(name+'.tsv'))
    assert tests and any(t['result']=='refused' for t in tests),tests
    for t in tests:
        assert t['result'] in ('refused','SURVIVED'),t
        if t['result']=='SURVIVED':survivors.add(key(t))
        faults.append(t)
assert survivors==allowed,survivors^allowed
Path('mutants.json').write_text(json.dumps(faults,indent=2))
print(len(faults),'kmutate trials,',len(survivors),'equivalent')
