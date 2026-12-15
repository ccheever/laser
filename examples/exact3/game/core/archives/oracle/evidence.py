"""Reject partial runs and derive each rung from files produced in this build."""
import csv, hashlib, json, os, platform, re, subprocess
from collections import Counter
from pathlib import Path

here = Path(os.environ['AR_DIR'])
rust = Path(os.environ['RUST_TREE'])
def pin(name, key):
    p = Path(os.environ.get("KPORT",".")) / name
    return p.read_text().strip() if p.exists() else os.environ[key]
def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()
def lean(t):
    j=json.loads(Path(t+'.json').read_text())
    assert j['lean_certify_ok'] and j['verification_mode']=='lean4'
    n=j['lean_approved_sites']
    return dict(approved=n,residual=j['lean_total_sites']-n)
def results(path):
    log=Path(path).read_text()
    assert 'FAILED' not in log
    rows=re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;',log)
    assert rows and any(int(a) for a,b in rows),path
    return dict(passed=sum(int(a) for a,b in rows),ignored=sum(int(b) for a,b in rows))

rows=list(csv.DictReader((here/'coverage.csv').open()))
paths=[r['rust_path'] for r in rows]
assert len(paths)==len(set(paths))
for row in rows:
    assert row['kind'] in ('test','src')
    assert row['status'] in (('replayed','partial') if row['kind']=='test' else ('complete','partial'))
    assert row['rung'] in ('1','2','3')
    assert all((here/f).is_file() for f in row['k_paths'].split())
for r in rows:
    assert int(r['rust_lines'])==(rust/r['rust_path']).read_bytes().count(b'\n')
tests=re.findall(r'(\d+)/(\d+) passed',Path('replay.log').read_text())
assert tests and all(a==b for a,b in tests)
records=Counter()
for file,n,digest in csv.reader(Path('vectors.tsv').open(),delimiter='\t'):
    records[file.split('-',1)[0]]+=int(n)
    assert sha(Path('trace')/file)==digest==sha(Path('comparison/trace')/file)
generators={}
for row in Path('generated.log').read_text().splitlines():
    name,n,ok=row.split()
    assert int(n)>=1_000_000 and 0<int(ok)<int(n)
    generators[name]=dict(cases=int(n),accepted=int(ok),refused=int(n)-int(ok))
assert set(generators)=={'new','open','assemble_autosave','compact_save'}
corpus={}
for line in Path('corpus.log').read_text().splitlines():
    m=re.match(r'(GC_AR_CORPUS_\w+): (\d+) cases, (\d+) (?:assembled|compacted), (\d+) answers',line)
    if m: corpus[m[1]]=dict(cases=int(m[2]),accepted=int(m[3]),answers=int(m[4]))
assert len(corpus)==16 and all(c['accepted']<c['cases'] for c in corpus.values()) and sum(c['accepted'] for c in corpus.values())>0
assert Path('corpus_run.log').read_text().strip()=='0'
m=re.fullmatch(r'records (\d+) kept (\d+) writes (\d+) small (\d+)\n',Path('writes.log').read_text())
assert m and int(m[3])>0 and Path('writes_run.log').read_text().strip()=='0'
recorded=dict(records=int(m[1]),root_writes=int(m[3]),small_sections=int(m[4]))
def refusals(path):
    lines=Path(path).read_text().splitlines()
    assert lines and all(l.endswith(' refused') for l in lines)
    return len(lines)
log=Path('exact-game-core.log').read_text()
covered={}
for row in rows:
    if row['kind']!='test': continue
    path=row['rust_path']
    cases=re.findall(r'#\[test\]\s*fn (\w+)\(', (rust/path).read_text())
    assert cases
    for case in cases:
        assert re.search(r'^test (?:\w+::)*'+case+r' \.\.\. ok$',log,re.M),case
    covered[path]=len(cases)
assert 'assemble_column_spans_refuses_u32_overflow_instead_of_panicking ... ok' in log
assert results('record.log')==results('comparison/record.log')
wasm=Path('wasm.log').read_text()
assert 'save compaction passed' in wasm
prefixes=Path('prefix.lsrk').read_text().count('if gc_archives_prefix')
assert int(wasm.split()[0])==prefixes
report=dict(host=platform.platform(),exact3_pin=pin('exact3-pin','EXACT3_PIN'),
    compiler_pin=os.environ['K_PIN'],laser_sha256=sha(os.environ['LASER']),
    rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
    archive_sha256=sha('archive.lsrk'),vectors_sha256=sha('vectors.tsv'),
    rungs={
    '1':dict(command='laser verify archive.lsrk --lean --target=T --json and laser build archive.lsrk --lean --release --target=T',
        files=paths,statuses={r['rust_path']:r['status']+'/'+r['rung'] for r in rows},native64=lean('native64'),wasm32=lean('wasm32')),
    '2':dict(command='cargo build --offline --locked, rustc --test record.rs, laser test replay.lsrk, node oracle/wasm.mjs, python3 oracle/mutate.py, oracle/paired.sh, python3 oracle/providers.py, python3 oracle/writes.py, python3 oracle/regmut.py',
        files=paths,three_arm_passed=sum(int(a) for a,b in tests),prefixes=prefixes,
        compact_refusals=int(Path("refusals.count").read_text()),harvest=results('record.log'),native_traces=dict(records),generated=generators,corpus=dict(cases=sum(c['cases'] for c in corpus.values()),bases=corpus),recorded_writes=recorded,
        wasm=wasm.splitlines(),mutations=refusals('mutations.log'),regression_mutations=refusals('regmut.log'),skips=refusals('controls.log'),provider_skips=refusals('providers.log')),
    '3':dict(command='oracle/adapter/test.sh runs cargo test --offline --locked -p PACKAGE and compares integrated recordings with stock using diff -rq',
        files=paths,packages={p:results(p+'.log') for p in ['exact-game-core','exact-game-foresight']},
        bun=Path('bun.log').read_text().strip(),fixtures=covered,inline_overflow=True,matched_traces=sum(records.values()),
        integrated_harvest=results('comparison/record.log'))})
Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
print(json.dumps(report['rungs']['3'],indent=2))
