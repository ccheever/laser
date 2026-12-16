"""Attach validated local receipts to a successful group run."""
import csv, hashlib, json, os
from pathlib import Path

src=Path(__file__).resolve().parents[1]
work=Path(os.environ['CARGO_TARGET_DIR'])/'lower_groups'
report=work/'evidence.json'
evidence=json.loads(report.read_text())
assert evidence['rung3']['exact-core-eval']['hits']
assert hashlib.sha256((work/'groups.lsrk').read_bytes()).hexdigest()==evidence['source']
with (src/'mutation-survivors.tsv').open() as f:
    equivalents={(r['file'],r['line'],r['was'],r['became']) for r in csv.DictReader(f,delimiter='\t')}
files=[f for f in (src/'sources.txt').read_text().splitlines() if '/' not in f]
with (src/'oracle/mutations.tsv').open() as f:
    rows=list(csv.DictReader(f,delimiter='\t'))
assert len(rows)==2*len(files)
seen=set()
for name in files:
    code=(src/name).read_text().splitlines()
    sample=[r for r in rows if r['file']==name]
    assert len(sample)==2
    for r in sample:
        assert code[int(r['line'])-1].strip()==r['source'].strip()
        if r['result']=='refused':continue
        assert r['result']=='SURVIVED'
        seen.add((name,r['line'],r['was'],r['became']))
audit_equivalent=('grouped.lsrk','248','>','>=')
assert 'role.len>3' in (src/'grouped.lsrk').read_text().splitlines()[247]
assert equivalents==seen|{audit_equivalent}
evidence['sampled_mutations']=dict(command='./check.sh mutate',basis='checked-in campaign ledger',seed=371,per_file=2,
    compiler_pins=sorted({r['compiler'] for r in rows}),implementation_files=len(files),sample=len(rows),refused=len(rows)-len(seen),
    equivalent=len(seen),ledger='oracle/mutations.tsv',reasons='mutation-survivors.tsv')
live=json.loads((work/'live.json').read_text())
assert live['inputs_sha256']==(src/'oracle/live.sha256').read_text().strip()
assert live['additional']==0
expected={0}|{int(k[2:]) for k in evidence['rung2']['vectors'] if k.startswith('op')}
entries=evidence['installed_entries']
assert entries['entries']==entries['refused']==len(expected)
assert set(map(int,entries['operations']))==set(entries['discarded'])==expected
traces={name:sorted(set((work/name).read_bytes())) for name in
        ['contract-lower.trace','exact-core-eval.trace','compare.trace','extra/fixtures.trace']}
seen_ids=set().union(*traces.values())
assert seen_ids==expected,('missing runtime calls',expected-seen_ids,'extra',seen_ids-expected)
evidence['binding_traces']=traces
evidence['live_fixtures']=dict(command='python3 -B oracle/live.py',**live)
for op in (37,44):assert f'op {op} case ' in (work/f'survivor-{op}.log').read_text()
audit={'D2':6,'M3':6,'M5':9,'M8':10}
for label,op in audit.items():assert f'op {op} case ' in (work/(label+'.log')).read_text()
assert 'op 7 case ' in (work/'D2.log').read_text()
evidence['regressions']=dict(scope_exits=[6,7],command='./check.sh regressions',refused=[37,44],audit_refused=audit,audit_equivalent=['M10'])
report.write_text(json.dumps(evidence,indent=2)+'\n')
