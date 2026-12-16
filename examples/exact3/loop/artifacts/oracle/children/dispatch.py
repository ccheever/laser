"""Exercise the original worker settings and injected processor cases."""
import os,sys,json,hashlib,re,subprocess,tempfile
from pathlib import Path

here=Path.cwd()
work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'artifacts'
source=(Path(os.environ['RUST_TREE'])/'loop/src/tests/artifacts.rs').read_text()
fixtures=source[source.index('fn processor_budgets_require'):source.index('fn worker_and_test_thread_settings')]
cases=re.findall(r'\(("[^"]*"), (true|false), (true|false), (true|false)\)',fixtures)
assert len(cases)==7
assert all(word in fixtures for word in ['budget_ms = 500','cpu_ms: 712','elapsed_ms: 1','fixture failure','if quiet { 3 } else { 1 }'])
worker=source[source.index('fn worker_and_test_thread_settings'):source.index('fn doctest_failures')]
valid=re.findall(r'\.env\("EXACT_HOURLY_(?:WORKERS|TEST_THREADS)", "(\d+)"\)',worker)
bad=json.loads(re.search(r'for value in (\[.*\])',worker)[1])
assert valid==['2','1'] and bad==['0','wrong']
body=Path('oracle/children/hourly.lsrk').read_text()
for i,(counts,quiet,judged,success) in enumerate(cases):
    body+=f'''
fn test_lo_artifacts_processor_{i}() -> bool:
	return lo_artifacts_processor_case(topology: b{counts},quiet: {quiet},judged: {judged},succeeds: {success})
'''
for i,s in enumerate(valid+bad):
    body+=f'''
fn test_lo_artifacts_setting_{i}() -> bool:
	return lo_dispatch_setting(s: b"{s}")=={s if s in valid else 0}
'''
os.chdir(here.parent)
sys.path.insert(0,str(Path('oracle').resolve()))
import joined

with tempfile.TemporaryDirectory(dir=work) as tmp:
    folder=Path(tmp)
    stage={}
    joined.stage(folder,stage)
    groups=['schedule','process','storage','dispatch']
    for group in groups:
        joined.group_source(folder,group,joined.sources(group))
    (folder/'hourly_cases.lsrk').write_text(body)
    args=['test','hourly_cases.lsrk','--json','--native-timeout-ms','3600000']
    run=subprocess.run([os.environ['LASER'],*args],cwd=folder,text=True,capture_output=True)
    if run.returncode: print(run.stderr[:900],run.stdout[:900])
    run.check_returncode()
    report=json.loads(run.stdout)
    assert report['ok'] and report['entry_errors']==0 and report['passed']==12 and len(report['arms'])==3
    assert [e['status'] for e in report['entries']]==['complete']
    hashes={f.name:hashlib.sha256(f.read_bytes()).hexdigest() for f in sorted(folder.glob('*.lsrk'))}
    proof=dict(groups=groups,command='laser '+' '.join(args),arms=3,passed=12,processor=cases,worker=valid+bad,hashes=hashes)
    (work/'dispatch-proof.json').write_text(json.dumps(proof,indent=2)+'\n')
    print('Dispatch cases',report['passed'])
if __name__=='__main__' and '--record' in sys.argv:
    log=here/'evidence.json'
    e=json.loads(log.read_text())
    bound=set(e['rung3']['reached'])
    bound.update(row['case'] for row in e['rung3']['child_observations']['cases'] if row['entries'])
    assert len([k for k in bound if k.startswith('hourly::artifact_tests::')])==14
    e['rung2']['dispatch']=proof
    log.write_text(json.dumps(e,indent=2)+'\n')
